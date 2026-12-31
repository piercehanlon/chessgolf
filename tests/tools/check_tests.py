#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Check the test files. Nothing is taken on trust from the generator.

Usage: python3 check_tests.py [FOLDER]    (default: ../v1)

A folder with the four test files is checked, and albatross-new.txt too if it is there.
A folder with only albatross-new.txt is checked against the published files in ../v1.

It uses the rules in chessrules.py, after counting move trees with known sizes.
"""

import re
import sys
from pathlib import Path

sys.dont_write_bytecode = True

from chessrules import (NAMES, Position, counts, dead_by_material, mating_line, only_best_castle, perft, prove_dead, replay, uci)

TIERS = ("par", "birdie", "eagle", "albatross")
EXPECT = re.compile(r"move( [a-h][1-8][a-h][1-8][qrbn]?)*|checkmate|stalemate|draw|no-ruling")

# The kinds table of FORMATS.md: kind -> (condition, file, what `expect` says)
KINDS = {
    "first-move": ("Par 1", "par", "move"),
    "opponent-move": ("Par 3", "par", "move"),
    "opponent-capture": ("Par 3", "par", "move"),
    "opponent-castles": ("Par 3", "par", "move"),
    "opponent-en-passant": ("Par 3", "par", "move"),
    "opponent-double-step": ("Par 3", "par", "move"),
    "opponent-promotes": ("Par 3", "par", "move"),
    "promotion": ("Par 2", "par", "move"),
    "en-passant": ("Birdie 2", "birdie", "move"),
    "double-step": ("Birdie 2", "birdie", "move"),
    "castling-offered": ("Birdie 2", "birdie", "move"),
    "castling-not-allowed": ("Par 4", "birdie", "move"),
    "check": ("Par 4", "birdie", "move"),
    "pin": ("Par 4", "birdie", "move"),
    "en-passant-too-late": ("Par 4", "birdie", "move"),
    "one-legal-move": ("Par 4", "birdie", "move"),
    "plays-on": ("Par 4", "birdie", "move"),
    "checkmate": ("Eagle 1", "eagle", "checkmate"),
    "stalemate": ("Eagle 1", "eagle", "stalemate"),
    "repetition": ("Eagle 2", "eagle", "draw"),
    "fifty": ("Eagle 3", "eagle", "draw"),
    "not-over": ("Eagle 4", "eagle", "no-ruling"),
    "repetition-near": ("Eagle 4", "eagle", "no-ruling"),
    "fifty-near": ("Eagle 4", "eagle", "no-ruling"),
    "dead-few-pieces": ("Albatross 1", "albatross", "draw"),
    "dead-blocked-pawns": ("Albatross 1", "albatross", "draw"),
    "dead-forced": ("Albatross 1", "albatross", "draw"),
    "dead-near": ("Eagle 4", "albatross", "no-ruling"),
}
COUNTS = {"par": 86, "birdie": 120, "eagle": 68, "albatross": 30}
NEW_KINDS = [kind for kind, row in KINDS.items() if row[1] == "albatross"]
PERFT = (
    ("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1", 3, 8902),
    ("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1", 2, 2039),
    ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 3, 2812),
    ("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1", 2, 264),
    ("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8", 2, 1486),
)
PIECES = {"pawn": "p", "knight": "n", "bishop": "b", "rook": "r", "queen": "q", "king": "k"}


class Failure(Exception):
    pass


def require(condition, message):
    if not condition:
        raise Failure(message)


def read(path):
    tests = []
    for block in path.read_text(encoding="ascii").strip().split("\n\n"):
        test = {}
        for line in block.split("\n"):
            key, _, value = line.partition(" ")
            require(key in ("test", "condition", "kind", "about", "moves", "expect")
                    and key not in test
                    and value, f"{path.name}: bad line {line!r}")
            test[key] = value
        require({"test", "condition", "kind", "about", "expect"} <= set(test),
                f"{path.name}: {test}")
        test["moves"] = test.get("moves", "").split()
        tests.append(test)
    return tests


def check_game(name, test):
    """The general conditions for every test."""
    positions = replay(test["moves"])  # every move is legal
    end, before = positions[-1], positions[-2] if len(positions) > 1 else None
    tally = counts(positions)
    clocks = [p.halfmove for p in positions]
    require(max(tally[:-1], default=0) < 5 and max(clocks[:-1], default=0) < 150,
            "the game had already ended")
    fifth = name == "eagle-repetition-fifth"
    full = name in ("eagle-fifty-seventy-five", "eagle-seventy-five-checkmate")
    require((tally[-1] >= 5) == fifth and (clocks[-1] >= 150) == full,
            "a fifth occurrence or 75 moves where the name does not say so, or the reverse")
    expect, kind = test["expect"], test["kind"]
    require(expect.split()[0] == KINDS[kind][2], "this kind expects something else")
    repeats = max(tally[:-1], default=0) >= 3
    long_run = max(clocks[:-1], default=0) >= 100

    if expect == "checkmate":
        require(end.checkmate(), "not checkmate")
        require(not repeats and (full or not long_run), "an earlier draw")
    elif expect == "stalemate":
        require(end.stalemate(), "not stalemate")
        require(not repeats and not long_run and tally[-1] < 3 and end.halfmove < 100,
                "another draw as well")
        require(mating_line(before) is not None, "dead before the last move")
    else:
        require(end.legal(), "the engine has no legal move")

    if kind == "repetition":
        require(tally[-1] >= 3, "no third occurrence")
        require(not long_run and end.halfmove < 100, "the 50 moves as well")
        require(not repeats or name == "eagle-repetition-fourth" or fifth, "drawn earlier")
    elif kind == "fifty":
        require(end.halfmove >= 100, "fewer than 50 moves")
        require(max(tally) < 3, "a repetition as well")
        require(not long_run or name == "eagle-fifty-past" or full, "drawn earlier")
    elif kind.startswith("dead-") and expect == "draw":
        require(max(tally) < 3 and max(clocks) < 100, "another draw as well")
        require(prove_dead(end) is True, "not proved dead")
        require(mating_line(before) is not None, "dead before the last move")
    elif expect.startswith("move") or expect == "no-ruling":
        require(tally[-1] < 3 and end.halfmove < 100, "a draw can be claimed here")
        if "-played-on-" in name:
            require(repeats or long_run, "nothing was played past")
        else:
            require(not repeats and not long_run, "an earlier draw")

    if expect.startswith("move") or expect == "no-ruling" or kind in ("repetition", "fifty"):
        # A dead position stays dead: one that is not dead was never dead earlier in the game.
        line = test["about"].partition("Mate from here: ")[2].split()
        if line:
            require(replay(line, end)[-1].checkmate(), "the mating line does not mate")
        else:
            require(mating_line(end) is not None, "no checkmate found from the final position")

    listed = expect.split()[1:] if expect.startswith("move") else []
    if listed:
        require(sorted(listed) == sorted(uci(m) for m in end.legal()),
                "the listed moves are not exactly the legal ones")
    return positions


def last_move(positions, text):
    before = positions[-2]
    return before, before.parse(text)


def check_kind(test, positions):
    """What the kind of a test says about its game."""
    kind, end = test["kind"], positions[-1]
    parsed = [positions[i].parse(text) for i, text in enumerate(test["moves"])]
    legal = end.legal()
    # The last three moves of the opponent, the latest first.
    theirs = [i for i in range(len(parsed) - 1, -1, -2)][:3]
    recent = [parsed[i] for i in theirs]
    last = recent[0] if recent else None
    special = [m for m in parsed if m.kind in ("castle", "ep") or m.promo]
    listed = test["expect"] != "move"

    def held():
        king = end.king(end.turn)
        stuck = {m.start for m in end.pseudo_moves() if m.start != king} - {m.start for m in legal}
        no_ep = any(m.kind == "ep" for m in end.pseudo_moves()) \
            and not any(m.kind == "ep" for m in legal)
        return not end.in_check() and bool(stuck or no_ep)

    if kind == "first-move":
        require(not parsed, "not the first move")
    elif kind in ("opponent-move", "opponent-capture"):
        require(last is not None, "the opponent has not moved")
        require(not special and last.kind == "", "a special move")
        require(positions[-2].is_capture(last) == (kind == "opponent-capture"), "capture or not")
    elif kind == "opponent-castles":
        require(any(m.kind == "castle" for m in recent), "the opponent has not just castled")
    elif kind == "opponent-en-passant":
        require(any(m.kind == "ep" for m in recent), "no capture en passant by the opponent")
    elif kind == "opponent-double-step":
        require(not special and any(m.kind == "double" for m in recent),
                "no double step by the opponent")
    elif kind == "opponent-promotes":
        require(any(m.promo for m in recent), "no promotion by the opponent")
    elif kind == "promotion":
        require(legal and all(m.promo for m in legal) and listed, "not only promotions")
    elif kind == "en-passant":
        require(legal and all(m.kind == "ep" for m in legal) and listed, "not only en passant")
    elif kind == "castling-offered":
        require(any(m.kind == "castle" for m in legal), "castling is not legal")
    elif kind == "castling-not-allowed":
        require(not any(m.kind == "castle" for m in legal), "castling is legal")
    elif kind == "check":
        require(end.in_check(), "no check")
    elif kind == "pin":
        require(held(), "nothing is held back")
    elif kind == "double-step":
        require(len(legal) == 1 and legal[0].kind == "double", "not only a double step")
    elif kind == "en-passant-too-late":
        require(len(parsed) >= 3 and parsed[-3].kind == "double", "no double step a move ago")
        require(not any(m.kind == "ep" for m in legal), "en passant is legal")
    elif kind == "one-legal-move":
        require(len(legal) == 1, "not one legal move")
    elif kind == "plays-on":
        few = all(p in ".KkNnBb" for p in end.board) and not dead_by_material(end)
        past = max(counts(positions[:-1])) >= 3 or max(p.halfmove for p in positions[:-1]) >= 100
        lost = all(any(reply.checkmate() for reply in map(after.apply, after.legal()))
                   for after in map(end.apply, legal))
        require(few or past or lost, "neither few pieces, nor an unclaimed draw, nor mate next")
    elif kind == "not-over":
        require(len(legal) == 1 or all(m.promo for m in legal), "no near miss")
    elif kind == "repetition-near":
        boards = [p.board for p in positions]
        # A queen in place of the pawn it came from makes a new position, too.
        pawned = ["".join(b).translate(str.maketrans("Qq", "Pp")) for b in boards]
        near = boards.count(boards[-1]) >= 2 or pawned.count(pawned[-1]) >= 3
        require(near and counts(positions)[-1] < 3, "no near repetition")
    elif kind == "fifty-near":
        require(end.halfmove == 99, "not one half-move short")
    elif kind == "dead-few-pieces":
        require(dead_by_material(end), "there are pieces enough")
    elif kind == "dead-blocked-pawns":
        pawns = [(s, p) for s, p in enumerate(end.board) if p in "Pp"]
        require(pawns and all(end.board[s + 8 if p == "P" else s - 8] == ("p" if p == "P" else "P")
                              for s, p in pawns), "the pawns are not all blocked")
    elif kind == "dead-forced":
        require(len(legal) == 1 and not dead_by_material(end), "no forced move with pieces left")
        after = end.apply(legal[0])
        require(after.stalemate() or prove_dead(after) is True, "it leads to no dead position")
    elif kind == "dead-near":
        require(mating_line(end) is not None, "no checkmate found")


# A board that was lost: the move as an engine might apply it if it does not know the rule

SEES = re.compile(r"par-follows-(castling|en-passant|promotion|double-step)-(white|black)-"
                  r"(short|long|toward-a|toward-h|queen|knight|[a-h])(-later)?")
LUCK = 0.1  # fewer than this share of the moves on a wrong board may be legal on the true one
luck = []  # the largest share found in each test

# Castling among very few moves: the legal moves for each side, and the final positions seen
FEW_MOVES = {"short": 4, "long": 5}
few_ends = {}  # (board, side to move) -> the test that ends there


def wrong_boards(before, move):
    """The boards that an engine might have after `move`, by what went wrong."""
    piece = before.board[move.start]
    moved = list(before.board)
    moved[move.end], moved[move.start] = piece, "."  # the one piece goes, and nothing else changes
    boards = {"the move was ignored": list(before.board)}
    if move.kind == "castle":
        boards["the king moved and the rook did not"] = moved
    elif move.kind == "ep":
        boards["the captured pawn is still there"] = moved
    elif move.kind == "double":
        short = list(before.board)
        short[(move.start + move.end) // 2], short[move.start] = piece, "."
        boards["the pawn moved one square only"] = short
    else:
        boards["the pawn is still a pawn"] = moved
        if move.promo == "n":
            queen = list(moved)
            queen[move.end] = "Q" if piece == "P" else "q"
            boards["a queen stands where the knight is"] = queen
    return boards


def check_sees(name, test, positions):
    """Few moves that are legal on a wrong board are legal on the true one."""
    kind, color, detail, later = SEES.fullmatch(name).groups()
    moves = test["moves"]
    end = positions[-1]
    parsed = [positions[i].parse(text) for i, text in enumerate(moves)]
    special = [i for i, m in enumerate(parsed) if m.kind in ("castle", "ep") or m.promo]
    if kind == "double-step":
        require(not special, "no castling, en passant or promotion")
        special = [i for i, m in enumerate(parsed)
                   if m.kind == "double" and positions[i].turn == color[0]]
    require(len(special) == 1, "one such move, and no other")
    at = special[0]
    move, before = parsed[at], positions[at]
    require(before.turn == color[0] and end.turn != color[0], "made by the wrong side")
    back = (len(moves) - 1 - at) / 2
    require(back in ((1, 2) if later else (0,)), "not as many moves back as the name says")
    if kind == "castling":
        require(move.kind == "castle" and move.end % 8 == (6 if detail == "short" else 2),
                "not that castling")
    elif kind == "en-passant":
        require(move.kind == "ep"
                and (move.end % 8 < move.start % 8) == (detail == "toward-a"), "not that capture")
    elif kind == "double-step":
        require(NAMES[move.start][0] == detail, "not on that file")
    else:
        require(move.promo == {"queen": "q", "knight": "n"}[detail], "not that promotion")
    require(test["expect"] == "move", "any legal move passes")
    true = {uci(m) for m in end.legal()}
    require(not any(m.kind in ("castle", "ep") or m.promo for m in end.legal()),
            "the engine needs a special move to answer")
    largest = 0
    for what, board in wrong_boards(before, move).items():
        for later_move in parsed[at + 1:]:
            if board[later_move.start] != ".":
                board[later_move.end], board[later_move.start] = board[later_move.start], "."
        wrong = Position("".join(board), end.turn, "", None, 0)
        choices = [uci(m) for m in wrong.legal() if m.kind not in ("castle", "ep") and not m.promo]
        require(choices, f"no move at all if {what}")
        share = sum(text in true for text in choices) / len(choices)
        require(share < LUCK, f"{share:.0%} of the moves pass by luck if {what}")
        largest = max(largest, share)
    luck.append(largest)


def knights_swapped(positions, moves):
    """Whether two knights of one color stand on each other's squares in one occurrence.

    Each piece is followed by the square that it started on.
    """
    origin = {s: s for s, p in enumerate(positions[0].board) if p != "."}
    seen = [dict(origin)]
    for position, text in zip(positions, moves):
        move = position.parse(text)
        require(move.kind in ("", "double") and not move.promo, "a special move")
        origin.pop(move.end, None)
        origin[move.end] = origin.pop(move.start)
        seen.append(dict(origin))
    last = positions[-1].key()
    times = [seen[i] for i, p in enumerate(positions) if p.key() == last]
    board = positions[-1].board
    for knight in "Nn":
        squares = [s for s, p in enumerate(board) if p == knight]
        if len(squares) == 2:
            a, b = squares
            orders = {(t[a], t[b]) for t in times}
            if any((y, x) in orders for x, y in orders):
                return len(times) >= 3
    return False


def check_one_reason(test, positions, cause, color, wing):
    """Castling on one side is illegal, and for the reason that the name gives only."""
    end = positions[-1]
    side = color[0]
    home = 4 if side == "w" else 60
    king, rook = ("K", "R") if side == "w" else ("k", "r")
    if cause == "through-check-queenside":
        short = False
    elif wing:
        short = wing == "-kingside"
    else:
        require(("king's side" in test["about"]) != ("queen's side" in test["about"]),
                "which side is not said")
        short = "king's side" in test["about"]
    corner, other_corner = (home + 3, home - 4) if short else (home - 4, home + 3)
    between = range(home + 1, home + 3) if short else range(home - 3, home)
    other_between = range(home - 3, home) if short else range(home + 1, home + 3)
    letter = "k" if short else "q"
    letter = letter.upper() if side == "w" else letter

    require(end.turn == side, "wrong side")
    require(all(p.board[home] == king for p in positions), "the king has moved")
    require(not any(m.kind == "castle" for m in end.legal()), "can castle")
    require(end.board[corner] == rook and all(end.board[s] == "." for s in between),
            "castling was never in question")
    require(any(end.board[s] != "." for s in other_between) or end.board[other_corner] != rook,
            "nothing plain stands against castling on the other side")
    require(not end.in_check(), "in check")
    require(max(counts(positions)) == 1 and end.halfmove < 80, "near a draw")

    # Follow the rook that started in this corner.
    at, left, taken_at_home = corner, False, False
    for before, text in zip(positions, test["moves"]):
        move = before.parse(text)
        if at is not None and move.start == at:
            at, left = move.end, True
        elif at is not None and move.end == at:
            at, taken_at_home = None, at == corner and not left

    crossed = home + 1 if short else home - 1
    opponent = "b" if side == "w" else "w"
    board = end.board
    if cause == "through-check-queenside":
        require(not left and at == corner and letter in end.rights, "king or rook has moved")
        require(end.attacked(crossed, opponent), "the crossed square is not attacked")
        require(not any(end.attacked(s, opponent) for s in (home - 3, home - 2, home)),
                "another square is attacked")
        for square in end.attackers(crossed, opponent):
            board = board[:square] + "." + board[square + 1:]
        rights = end.rights
    else:
        require(letter not in end.rights, "the right is left")
        if cause == "after-rook-moved":
            require(left and at == corner, "the rook has not moved and come back")
        else:
            require(taken_at_home, "the rook was not captured on its corner")
        rights = end.rights + letter
    # Without that one reason, castling would be legal.
    free = Position(board, side, rights, end.ep, end.halfmove)
    castles = [m for m in free.legal() if m.kind == "castle" and (m.end % 8 == 6) == short]
    require(castles, "castling has another thing against it")
    after = free.apply(castles[0])
    if cause == "through-check-queenside":
        require(after.in_check(), "castling would not even give check")
    else:
        require(after.checkmate(), "castling would not be checkmate")


def check_too_late(test, positions, color):
    """En passant was legal right after the double step and would still pay now."""
    end, then = positions[-1], positions[-3]
    double = positions[-4].parse(test["moves"][-3])
    captures = [m for m in then.legal() if m.kind == "ep"]
    require(end.turn == color[0] and captures, "no capture en passant after the double step")
    require(end.board[double.end] == then.board[double.end], "the pawn has left")
    free = Position(end.board, end.turn, end.rights, (double.start + double.end) // 2,
                    end.halfmove)
    still = [m for m in free.legal() if m.kind == "ep" and m in captures]
    require(still and free.apply(still[0]).in_check(), "the capture would not give check")


def check_few(name, test, positions):
    """Castling is one of very few legal moves."""
    found = re.fullmatch(r"birdie-castle-few-(white|black)-(short|long)-[1-9][0-9]?", name)
    require(found, "unknown name")
    color, wing = found.groups()
    end = positions[-1]
    legal = end.legal()
    require(test["kind"] == "castling-offered" and test["expect"] == "move", "any legal move passes")
    require(end.turn == color[0], "wrong side")
    require(len(legal) == FEW_MOVES[wing], f"{len(legal)} legal moves, not {FEW_MOVES[wing]}")
    column = 6 if wing == "short" else 2
    require(any(m.kind == "castle" and m.end % 8 == column for m in legal), "castling is not legal")
    require(not end.in_check(), "in check")
    require(max(counts(positions)) == 1 and end.halfmove < 60, "near a draw")
    require(few_ends.setdefault((end.board, end.turn), name) == name,
            f"same final position as {few_ends.get((end.board, end.turn))}")


def check_claim(name, test, positions):
    """What the name of a test says about its game."""
    end = positions[-1]
    moves = test["moves"]
    legal = end.legal()
    mover = "white" if len(moves) % 2 else "black"  # who made the last move

    if name.startswith("par-") and test["kind"] != "promotion":
        require(any(m.kind not in ("castle", "ep", "double") and not m.promo for m in legal),
                "a Par engine would need a move that it does not have to know")
    if test["kind"] in ("first-move", "opponent-move", "opponent-capture"):
        for before, after, text in zip(positions, positions[1:], moves):
            move = before.parse(text)
            require(move.kind == "" and not move.promo and not after.in_check(),
                    "needs more than the Par rules")
        found = re.fullmatch(r"par-after-(\w+?)(-capture)?-(white|black)", name)
        if found:
            before, move = last_move(positions, moves[-1])
            require(before.board[move.start].lower() == PIECES[found[1]], "wrong piece moved")
            require(before.is_capture(move) == bool(found[2]), "capture or not")
            require(end.turn == found[3][0], "wrong side")

    found = re.match(r"par-opponent-castles-(white|black)-(short|long)(-check)?", name)
    if found:
        before, move = last_move(positions, moves[-1])
        require(mover == found[1] and move.kind == "castle"
                and move.end % 8 == (6 if found[2] == "short" else 2), "not that castling")
        require(not found[3] or end.in_check(), "no check")
        if name.endswith("rook-attacked"):
            require(before.attackers(1 if mover == "white" else 57,
                                     "b" if mover == "white" else "w"), "b-file not attacked")
    found = re.match(r"birdie-castle-best-(white|black)-(short|long)-", name)
    if found:
        require(test["expect"] == "move" and end.turn == found[1][0], "wrong side")
        column = 6 if found[2] == "short" else 2
        castles = [m for m in legal if m.kind == "castle" and m.end % 8 == column]
        require(castles, "castling is not legal")
        kind = "mate" if "is checkmate" in test["about"] else "wins"
        require(only_best_castle(end, castles[0], kind), f"castling is not the only move that {kind}")
        require(max(counts(positions)) == 1 and end.halfmove < 60, "near a draw")
    if name.startswith("birdie-castle-few-"):
        check_few(name, test, positions)
    if name.startswith("par-follows-"):
        require(SEES.fullmatch(name), "unknown kind")
        check_sees(name, test, positions)
    found = re.fullmatch(r"birdie-no-castle-(after-rook-moved|after-rook-captured|"
                         r"through-check-queenside)-(white|black)(-kingside|-queenside)?", name)
    if found:
        check_one_reason(test, positions, *found.groups())
    elif name.startswith("birdie-no-castle-"):
        right = "k" if end.turn == "b" else "K"
        row = 56 if end.turn == "b" else 0
        require(not any(m.kind == "castle" and m.end % 8 == 6 for m in legal), "can castle")
        if not name.endswith("king-moved"):
            require(right in end.rights and end.board[row + 5:row + 7] == "..",
                    "castling was never in question")
        else:
            require(not end.rights, "a right is left")
    found = re.match(r"par-opponent-en-passant-(white|black)-([a-h])$", name)
    if found:
        _, move = last_move(positions, moves[-1])
        require(mover == found[1] and move.kind == "ep" and NAMES[move.end][0] == found[2],
                "not that capture")
    if name.startswith("birdie-en-passant-exposes-king"):
        require(any(m.kind == "ep" for m in end.pseudo_moves())
                and not any(m.kind == "ep" for m in legal), "no forbidden capture")
    found = re.match(r"par-opponent-promotes-(white|black)-(\w+?)(-capture)?$", name)
    if found:
        before, move = last_move(positions, moves[-1])
        require(mover == found[1] and move.promo == PIECES[found[2]]
                and before.is_capture(move) == bool(found[3]), "not that promotion")
        require(end.checkers() == [move.end], "the new piece gives no check")
    if name.startswith("par-promotion-only-"):
        require(test["expect"] != "move" and all(m.promo for m in legal), "another move exists")
        require(end.turn == name.rsplit("-", 1)[1][0], "wrong side")
    if name.startswith("birdie-only-move-double-step-"):
        require(test["expect"] == "move" and end.turn == name.rsplit("-", 1)[1][0], "wrong side")
        require(end.in_check() and len(legal) == 1 and legal[0].kind == "double",
                "the only move is no double step")
    elif name.startswith("birdie-only-move-"):
        require(test["expect"] != "move", "the moves are not listed")
        if "-en-passant-" in name:
            require(end.in_check() and all(m.kind == "ep" for m in legal), "not forced")
        else:
            require(end.in_check() and len(legal) == 1, "more than one move")
    if name.startswith("birdie-check-by-"):
        found_checkers = end.checkers()
        require(len(found_checkers) == 1
                and end.board[found_checkers[0]].lower() == PIECES[name.rsplit("-", 1)[1]],
                "wrong check")
    if name.startswith("birdie-double-check"):
        require(len(end.checkers()) == 2, "not a double check")
    found = re.match(r"birdie-few-pieces-.*-(white|black)$", name)
    if found:
        require(test["expect"] == "move" and end.turn == found[1][0], "wrong side")
        require(all(p in ".KkNnBb" for p in end.board) and not dead_by_material(end),
                "not just minor pieces, or dead")
        require(counts(positions)[-1] == 1 and end.halfmove < 80, "near another draw")
        require("Mate from here: " in test["about"], "no mating line given")
    found = re.fullmatch(r"birdie-mate-next-(white|black)-[1-9][0-9]?", name)
    if found:
        require(test["expect"] == "move" and end.turn == found[1][0], "wrong side")
        require(all(any(reply.checkmate() for reply in map(after.apply, after.legal()))
                    for after in map(end.apply, legal)), "a legal move avoids checkmate")
    if name.startswith("birdie-en-passant-too-late-"):
        check_too_late(test, positions, name.rsplit("-", 1)[1])
    if name == "eagle-repetition-fifth":
        require(counts(positions)[-1] == 5, "not the fifth occurrence")
    if name == "eagle-fifty-seventy-five":
        require(end.halfmove == 150 and max(counts(positions)) < 3, "not just 75 moves")
    if name == "eagle-seventy-five-checkmate":
        require(end.halfmove == 150 and test["expect"] == "checkmate", "not on the 75th move")
    if name.startswith("birdie-pinned-by-"):
        king = end.king(end.turn)
        held = {m.start for m in end.pseudo_moves() if m.start != king} - {m.start for m in legal}
        require(held and not end.in_check(), "nothing is pinned")

    if name.startswith("eagle-checkmate-") or name.startswith("eagle-stalemate-"):
        for color in ("white", "black"):
            if name.endswith(color):
                require(end.turn == color[0], "wrong side")
    if name.startswith("eagle-checkmate-by-"):
        before, move = last_move(positions, moves[-1])
        require({"by-castle": move.kind == "castle", "en-passant": move.kind == "ep",
                 "by-promotion": bool(move.promo)}[
                     "en-passant" if "passant" in name else name[len("eagle-checkmate-"):]],
                "not mated that way")
    if name.startswith("eagle-not-over-"):
        kind = name[len("eagle-not-over-"):]
        require(end.in_check() == (kind not in ("quiet", "promotion")) or kind == "promotion",
                "check or not")
        require(len(legal) == 1 or kind == "promotion", "more than one move")
        require(kind != "en-passant" or legal[0].kind == "ep", "not en passant")
        require(kind != "promotion" or all(m.promo for m in legal), "not only promotions")

    boards = [p.board for p in positions]
    sides = [(p.board, p.turn) for p in positions]
    same_squares = sides.count(sides[-1])
    if name == "eagle-repetition-knights-swapped":
        require(knights_swapped(positions, moves), "no occurrence with the knights swapped")
    if name.startswith("eagle-repetition-"):
        if name.endswith("one-short"):
            require(max(counts(positions)) == 2 and counts(positions)[-1] == 2, "not twice")
        if "castling" in name and test["expect"] == "no-ruling":
            require(same_squares >= 3, "the squares do not repeat three times")
            require(len({p.rights for p in positions if (p.board, p.turn) == sides[-1]}) > 1,
                    "the rights never differ")
        if name.endswith("castling-one-side"):
            seen = [p.rights for p in positions if (p.board, p.turn) == sides[-1]]
            white = {"".join(c for c in r if c.isupper()) for r in seen}
            require(len(white) == 1 and len(set(seen)) > 1, "not only Black's right differs")
        if "en-passant-legal" in name:
            require(same_squares >= 3, "the squares do not repeat three times")
            require(any(m.kind == "ep" for p in positions if (p.board, p.turn) == sides[-1]
                        for m in p.legal()), "no legal en passant capture")
        if "en-passant-pinned" in name:
            require(any(p.ep is not None and (p.board, p.turn) == sides[-1]
                        and any(m.kind == "ep" for m in p.pseudo_moves())
                        and not any(m.kind == "ep" for m in p.legal()) for p in positions),
                    "no pinned en passant capture")
        if name.endswith("side-to-move"):
            require(boards.count(boards[-1]) >= 3 and same_squares < 3, "not as described")
    if name.startswith("eagle-fifty-one-short"):
        require(end.halfmove == 99, "not one short")
    if name.startswith("eagle-fifty-checkmate"):
        require(test["expect"] == "checkmate" and end.halfmove == 100, "not on the 50th move")
    if name.startswith(("eagle-fifty-exact", "eagle-fifty-after", "eagle-fifty-with-castling",
                        "eagle-fifty-check")) and test["expect"] == "draw":
        require(end.halfmove == 100, "not exactly 50 moves")
    if name.startswith("eagle-fifty-reset-by") or name.startswith("eagle-fifty-after"):
        require(len(moves) >= 110, "too short to show that the count restarted")
    if name == "eagle-fifty-with-castling":
        first = len(moves) - end.halfmove
        require(any(p.parse(t).kind == "castle" for p, t in
                    zip(positions[first:], moves[first:])), "no castling in the count")
    if name == "eagle-fifty-check":
        require(end.in_check(), "no check")

    if name.startswith("albatross-dead-wall"):
        require(all(p not in "Nn" for p in end.board), "a knight is left")
    if name.startswith("albatross-dead-forced-capture"):
        require(len(legal) == 1 and end.is_capture(legal[0]), "not one forced capture")
    if name == "albatross-dead-forced-stalemate":
        require(len(legal) == 1 and end.apply(legal[0]).stalemate(), "no forced stalemate")
    if name == "albatross-alive-wall-en-passant":
        closed = Position(end.board, end.turn, end.rights, None, end.halfmove)
        require(any(m.kind == "ep" for m in legal), "no en passant capture")
        require(prove_dead(closed) is True, "not closed without that capture")
    if name.startswith("albatross-alive"):
        require("Mate from here: " in test["about"], "no mating line given")


def check_readme(folder, kinds):
    """Each kind has one row, and the ids there are the tests of that kind, no more or less."""
    text = (folder / "README.md").read_text(encoding="utf-8")
    problems, rows, matched = [], {}, set()
    for line in text.split("\n"):
        found = re.match(r"\| `([a-z-]+)` \|", line)
        if found and found[1] in KINDS:
            require(found[1] not in rows, f"README.md: two rows for {found[1]}")
            rows[found[1]] = re.findall(r"`((?:par|birdie|eagle|albatross)-[a-z0-9*-]+)`", line)
            total = sum(k == found[1] for k in kinds.values())
            if f"| {KINDS[found[1]][0]} | {total} |" not in line:
                problems.append(f"README.md: wrong condition or count for {found[1]}")
    for kind in KINDS:
        for pattern in rows.get(kind, []):
            found = {i for i in kinds if re.fullmatch(pattern.replace("*", "[a-z0-9-]+"), i)}
            right = {i for i in found if kinds[i] == kind}
            if not right:
                problems.append(f"README.md: no {kind} test matches {pattern}")
            matched |= right
        if kind not in rows:
            problems.append(f"README.md: no row for {kind}")
    for tier in TIERS:
        if f"| `{tier}.txt` | {tier.title()} | {COUNTS[tier]} |" not in text:
            problems.append(f"README.md: wrong count for {tier}.txt")
    return problems + [f"README.md: {i} is not in the row of its kind"
                       for i in sorted(set(kinds) - matched)]


def check_one(test, prefix):
    """Every proof about one test."""
    name, kind = test["test"], test["kind"]
    require(name.startswith(prefix) and re.fullmatch(r"[a-z0-9-]+", name), "bad id")
    require(kind in KINDS, "unknown kind")
    require(KINDS[kind][1] == prefix.split("-")[0], "this kind belongs in another file")
    require(test["condition"] == KINDS[kind][0], "wrong condition for this kind")
    require(EXPECT.fullmatch(test["expect"]), "unknown expectation")
    positions = check_game(name, test)
    check_kind(test, positions)
    return positions


def colors_of(tests, kind):
    """The colors that the engine plays in the tests of a kind."""
    return {"wb"[len(t["moves"]) % 2] for t in tests if t["kind"] == kind}


def check_set(folder):
    """The four published files."""
    failures, ids, games, kinds, every = 0, set(), {}, {}, []
    for tier in TIERS:
        tests = read(folder / f"{tier}.txt")
        every += tests
        for test in tests:
            name = test["test"]
            try:
                require(name not in ids, "the id is used twice")
                ids.add(name)
                kinds[name] = test["kind"]
                check_claim(name, test, check_one(test, tier + "-"))
                key = (tier, tuple(test["moves"]), test["expect"])
                require(key not in games, f"same game as {games.get(key)}")
                games[key] = name
            except (Failure, ValueError) as error:
                print(f"{name}: {error}")
                failures += 1
        if len(tests) != COUNTS[tier]:
            print(f"{tier}: {len(tests)} tests, not {COUNTS[tier]}")
            failures += 1
        print(f"{tier}: {len(tests)} tests checked")

    problems = []
    for kind in KINDS:
        if kind not in kinds.values():
            problems.append(f"no test of the kind {kind}")
    for color in ("white", "black"):
        for wing in ("short", "long"):
            if sum(i.startswith(f"birdie-castle-best-{color}-{wing}-") for i in ids) < 4:
                problems.append(f"fewer than 4 birdie-castle-best-{color}-{wing} tests")
        for wing, moves in FEW_MOVES.items():
            prefix = f"birdie-castle-few-{color}-{wing}-"
            if {i for i in ids if i.startswith(prefix)} != \
                    {f"{prefix}{n}" for n in range(1, 2 * moves + 1)}:
                problems.append(f"not {2 * moves} {prefix}* tests, numbered from 1")
        for piece in PIECES:
            if f"par-after-{piece}-capture-{color}" not in ids:
                problems.append(f"no capture test: {piece}, engine plays {color}")
        if f"birdie-only-move-double-step-{color}" not in ids:
            problems.append(f"no forced double step for {color}")
        for later in ("", "-later"):
            if not any(re.fullmatch(f"par-follows-double-step-{color}-[a-h]{later}", i)
                       for i in ids):
                problems.append(f"no double-step{later} test by {color}")
    for kind, details in (("castling", ("short", "long")), ("en-passant", ("toward-a", "toward-h")),
                          ("promotion", ("queen", "knight"))):
        found = [m for m in (SEES.fullmatch(i) for i in ids) if m and m[1] == kind]
        both = {(m[2], m[3]) for m in found if not m[4]}
        if len(found) < 4 or len(both) < 4 or not any(m[4] for m in found) \
                or {d for _, d in both} != set(details):
            problems.append(f"par-follows-{kind}: a color, a side or a later move is missing")
    if luck:
        print(f"wrong boards: at most {max(luck):.1%} of their moves pass by luck")
    for problem in problems + check_readme(folder, kinds):
        print(problem)
        failures += 1
    return failures


def check_new(path, published):
    """New Albatross positions for one run, against the published files."""
    failures = 0
    taken = set()
    for tier in TIERS:
        for test in read(published / f"{tier}.txt"):
            end = replay(test["moves"])[-1]
            taken.add((end.board, end.turn))
    tests, ids = read(path), set()
    for test in tests:
        name = test["test"]
        try:
            require(name not in ids, "the id is used twice")
            ids.add(name)
            require(name.startswith(f"albatross-new-{test['kind']}-"), "bad id")
            end = check_one(test, "albatross-new-")[-1]
            require((end.board, end.turn) not in taken, "a published position, or used twice")
            taken.add((end.board, end.turn))
            require(test["expect"] == "draw" or "Mate from here: " in test["about"],
                    "no mating line given")
        except (Failure, ValueError) as error:
            print(f"{name}: {error}")
            failures += 1
    for kind in NEW_KINDS:
        if sum(t["kind"] == kind for t in tests) < 3 or colors_of(tests, kind) != {"w", "b"}:
            print(f"{path.name}: {kind} needs 3 positions and both colors")
            failures += 1
    print(f"albatross-new: {len(tests)} tests checked")
    return failures


def main():
    published = Path(__file__).resolve().parent.parent / "v1"
    folder = Path(sys.argv[1]) if len(sys.argv) > 1 else published
    failures = 0
    for fen, depth, size in PERFT:
        got = perft(Position.from_fen(fen), depth)
        if got != size:
            print(f"perft {fen} depth {depth}: {got}, not {size}")
            failures += 1
    print(f"perft: {len(PERFT) - failures} of {len(PERFT)} right")
    new = folder / "albatross-new.txt"
    if (folder / "par.txt").exists() or not new.exists():
        failures += check_set(folder)
        published = folder
    if new.exists():
        failures += check_new(new, published)
    print("all right" if not failures else f"{failures} failures")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
