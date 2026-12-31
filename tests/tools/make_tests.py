#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Write the version 1 test sets. The output depends only on this file and chessrules.py.

Usage: python3 make_tests.py [OUTPUT_FOLDER]    (default: ../v1)
       python3 make_tests.py --new SEED --out FOLDER

The second form writes albatross-new.txt: new Albatross positions for one run. The same
seed gives the same file, and no position is one of the published ones in ../v1.
"""

import argparse
import random
import re
import sys
from collections import Counter
from heapq import heappop, heappush
from pathlib import Path

sys.dont_write_bytecode = True

from chessrules import (NAMES, Position, counts, dead_by_material, mating_line, prove_dead,
                        replay, square_color, uci)

TIERS = ("par", "birdie", "eagle", "albatross")
TESTS = {tier: [] for tier in TIERS}


# The condition that each kind of test is about (FORMATS.md, section 4)
CONDITIONS = {
    "first-move": "Par 1", "opponent-move": "Par 3", "opponent-capture": "Par 3",
    "opponent-castles": "Par 3", "opponent-en-passant": "Par 3", "opponent-double-step": "Par 3",
    "opponent-promotes": "Par 3", "promotion": "Par 2", "en-passant": "Birdie 2",
    "castling-offered": "Birdie 2", "castling-not-allowed": "Par 4", "check": "Par 4",
    "double-step": "Birdie 2", "en-passant-too-late": "Par 4",
    "pin": "Par 4", "one-legal-move": "Par 4", "plays-on": "Par 4", "checkmate": "Eagle 1",
    "stalemate": "Eagle 1", "repetition": "Eagle 2", "fifty": "Eagle 3", "not-over": "Eagle 4",
    "repetition-near": "Eagle 4", "fifty-near": "Eagle 4", "dead-few-pieces": "Albatross 1",
    "dead-blocked-pawns": "Albatross 1", "dead-forced": "Albatross 1", "dead-near": "Eagle 4",
}

# The kind of each test, by its id. The first pattern that fits decides.
KIND_OF = (
    ("par-start-", "first-move"),
    ("par-after-[a-z]+-capture-", "opponent-capture"),
    ("par-(reply|after)-", "opponent-move"),
    ("par-(opponent|follows)-(castles|castling)-", "opponent-castles"),
    ("par-(opponent|follows)-en-passant-", "opponent-en-passant"),
    ("par-follows-double-step-", "opponent-double-step"),
    ("par-(opponent-promotes|follows-promotion)-", "opponent-promotes"),
    ("par-promotion-only-", "promotion"),
    ("birdie-only-move-en-passant-", "en-passant"),
    ("birdie-castle-(best|few)-", "castling-offered"),
    ("birdie-no-castle-", "castling-not-allowed"),
    ("birdie-(check-by|double-check)-", "check"),
    ("birdie-(pinned-by|en-passant-exposes)-", "pin"),
    ("birdie-only-move-(king|block|capture)", "one-legal-move"),
    ("birdie-only-move-double-step-", "double-step"),
    ("birdie-en-passant-too-late-", "en-passant-too-late"),
    ("birdie-(few-pieces|played-on|mate-next)-", "plays-on"),
    ("eagle-(checkmate|fifty-checkmate|seventy-five-checkmate)", "checkmate"),
    ("eagle-stalemate-", "stalemate"),
    ("eagle-not-over-", "not-over"),
    ("eagle-repetition-(.*-one-short|castling-(?!rights-lost)|en-passant-legal|side-to-move|promoted)",
     "repetition-near"),
    ("eagle-repetition-", "repetition"),
    ("eagle-fifty-(one-short|reset-by)-", "fifty-near"),
    ("eagle-fifty-", "fifty"),
    ("albatross-dead-(bare-kings|knight|bishop|bishops|two-bishops|three-bishops)-",
     "dead-few-pieces"),
    ("albatross-dead-wall-", "dead-blocked-pawns"),
    ("albatross-dead-forced-", "dead-forced"),
    ("albatross-alive-", "dead-near"),
)


def kind_of(name):
    return next(kind for pattern, kind in KIND_OF if re.match(pattern, name))


def add(tier, name, about, moves, expect="move", kind=None):
    moves = moves.split() if isinstance(moves, str) else list(moves)
    replay(moves)
    name = f"{tier}-{name}"
    TESTS[tier].append((name, kind or kind_of(name), about, moves, expect))


def end(moves):
    moves = moves.split() if isinstance(moves, str) else moves
    return replay(moves)[-1]


def only_moves(moves):
    return "move " + " ".join(sorted(uci(m) for m in end(moves).legal()))


# Finding games by playing both sides

# The searches below try seeded games one after another. For the slow ones, this
# table names the first game that succeeds, so that the ones before it are skipped.
# Removing an entry changes only the running time.
FIRST = {
    "expose-line": 165,
    "expose-rank": 423,
    "forced-ep-white": 7951,
    "forced-rook-0": 61,
    "forced-stalemate": 77294,
    "mate-en-passant": 18170,
    "mate-queen-w-0": 99,
    "promotion-black-bishop-capture": 17,
    "promotion-white-bishop-capture": 26,
    "promotion-white-knight-capture": 26,
    "single-double-b": 2391,
    "single-double-w": 3511,
    "stale-blocked-b": 8,
    "stale-blocked-w": 7,
    "wall-en-passant": 40,
    "wall-even-files": 7,
    "wall-high": 2865,
    "wall-low": 10,
    "wall-two-bishops": 17,
}
HITS = {}  # search name -> the game that gave the result

def plain(position, move):
    """Moves a searched game may use on the way: nothing special."""
    return move.kind not in ("castle", "ep") and move.promo in ("", "q")


def weight(position, move):
    value = 1
    if position.is_capture(move):
        value += 7
    if position.board[move.start] in "Pp":
        advance = move.end // 8 if position.turn == "w" else 7 - move.end // 8
        value += advance
    return value


def pick(rng, choices, weights, fits):
    """A weighted random choice among those that fit. Only the drawn ones are tested."""
    while choices:
        i = rng.choices(range(len(choices)), weights)[0]
        if fits(*choices[i]):
            return choices[i]
        del choices[i], weights[i]
    return None


def find(seed, wanted, allow=plain, weigh=weight, length=120, tries=3000, keep=1, prefix=""):
    """Play games until `wanted(position, move, child)` holds. Return the shortest hit."""
    best, hits = None, 0
    prefix = prefix.split()
    head = replay(prefix)
    for attempt in range(FIRST.get(seed, 0), tries):
        rng = random.Random(f"{seed}/{attempt}")
        position, line = head[-1], list(prefix)
        seen = {p.key() for p in head}
        for _ in range(length):
            children = [(m, position.apply(m)) for m in position.legal()]
            found = [(m, c) for m, c in children
                     if wanted(position, m, c) and c.halfmove < 90 and c.key() not in seen]
            if found:
                move, _ = rng.choice(found)
                line.append(uci(move))
                if best is None or len(line) < len(best):
                    best, HITS[seed] = line, attempt
                hits += 1
                break
            usable = [(m, c) for m, c in children if allow(position, m)]
            picked = pick(rng, usable, [weigh(position, m) for m, _ in usable],
                          lambda m, c: c.halfmove < 90 and not dead_by_material(c)
                          and c.legal() and c.key() not in seen)
            if not picked:
                break
            move, position = picked
            line.append(uci(move))
            seen.add(position.key())
        if hits >= keep:
            return best
    if best:
        return best
    raise RuntimeError(f"nothing found for {seed}")


def endgame(seed, pieces, wanted, turns=60, length=40, tries=100):
    """Come down to `pieces` first, then play on until `wanted` holds."""
    for attempt in range(FIRST.get(seed, 0), turns):
        base = reach(f"{seed}-base-{attempt}", pieces)
        if not end(base).legal():
            continue
        try:
            line = find(f"{seed}-{attempt}", wanted, allow=open_game, length=length,
                        tries=tries, prefix=" ".join(base))
        except RuntimeError:
            continue
        HITS[seed] = attempt
        return line
    raise RuntimeError(f"nothing found for {seed}")


def open_game(position, move):
    return move.promo in ("", "q")


def _apart(piece, a, b):
    """A rough count of the moves a piece needs from `a` to `b`."""
    df, dr = abs(a % 8 - b % 8), abs(a // 8 - b // 8)
    if a == b:
        return 0
    kind = piece.upper()
    if kind == "K":
        return max(df, dr)
    if kind == "N":
        return max((df + 1) // 2, (dr + 1) // 2, (df + dr + 2) // 3)
    if kind == "P":
        forward = (b // 8 - a // 8) * (1 if piece == "P" else -1)
        return forward if df == 0 and forward > 0 else 1000
    if kind == "R":
        return 1 if 0 in (df, dr) else 2
    if kind == "B":
        return 1 if df == dr else 2
    return 1 if 0 in (df, dr) or df == dr else 2


def _to_go(board, goal):
    total, free = 0, [(s, p) for s, p in enumerate(goal) if p != "."]
    for s, piece in enumerate(board):
        if piece == ".":
            continue
        cost, i = min((_apart(piece, s, t), i) for i, (t, p) in enumerate(free) if p == piece)
        total += cost
        del free[i]
    return total


def steer(start, goal, turn, limit=20000):
    """Quiet moves from `start` to the placement `goal` with `turn` to move, or None."""
    queue, seen, order = [(0, 0, start, [])], {(start.board, start.turn)}, 0
    while queue and len(seen) < limit:
        _, _, position, line = heappop(queue)
        for m in position.legal():
            if position.is_capture(m) or m.promo or m.kind == "castle":
                continue
            child = position.apply(m)
            if (child.board, child.turn) in seen or child.halfmove >= 90:
                continue
            seen.add((child.board, child.turn))
            if child.board == goal and child.turn == turn:
                return line + [uci(m)]
            if not child.legal() or dead_by_material(child):
                continue
            order += 1
            cost = _to_go(child.board, goal) * 3 + len(line)
            heappush(queue, (cost, order, child, line + [uci(m)]))
    return None


def arrange(seed, fen, tries=60):
    """A game that ends in the placement and side to move of `fen`.

    `fen` may be a function that picks the placement after seeing where the pawns are.
    """
    pick_fen = fen if callable(fen) else lambda board: fen
    sample = fen("." * 64) if callable(fen) else fen
    codes = []
    goal = Position.from_fen(sample) if sample else None
    pieces = " ".join(material(goal).elements())
    for attempt in range(FIRST.get(seed, 0), tries):
        pawns = {NAMES[s]: p for s, p in enumerate(goal.board) if p in "Pp"} if goal else {}
        if pawns and not callable(fen):  # bring the pawns to their squares first
            officers = " ".join(p for p in goal.board if p not in ".KkPp")
            base, game = wall(f"{seed}-base-{attempt}", pawns, lambda _: True, officers)
        else:
            base = reach(f"{seed}-base-{attempt}", pieces)
            game = end(base)
        wanted = pick_fen(game.board)
        if not wanted or not game.legal():
            continue
        goal = Position.from_fen(wanted)
        if Counter(game.board) != Counter(goal.board):
            continue
        line = steer(game, goal.board, goal.turn)
        if line:
            HITS[seed] = attempt
            return base + line
    raise RuntimeError(f"cannot arrange {seed}")


def lively(position):
    """Not dead: a checkmate can still be reached."""
    return mating_line(position) is not None


def material(position):
    """The pieces on the board. Bishops carry the color of their square."""
    return Counter(p + str(square_color(s)) if p in "Bb" else p
                   for s, p in enumerate(position.board) if p != ".")


def shortest(seed, allowed, score, finished, width, length):
    """A short game from the start to a position that is `finished`, or None.

    All games grow by one move at a time, and only the `width` most promising ones go on.
    """
    rng = random.Random(seed)
    start = Position.from_fen()
    level = [(start, [], {(start.board, start.turn)})]
    for _ in range(length):
        found = {}
        for position, line, seen in level:
            for m in position.legal():
                if not allowed(position, m):
                    continue
                child = position.apply(m)
                key = (child.board, child.turn)
                if key in seen or key in found or child.halfmove >= 90:
                    continue
                value = score(child)
                if value is not None:
                    found[key] = (value + 8 * rng.random(), len(found), position, m, child,
                                  line, seen)
        level = []
        for _, _, position, move, child, line, seen in sorted(found.values()):
            if not child.legal():
                continue
            done = finished(position, child)
            if done:
                return line + [uci(move)]
            if done is None:
                level.append((child, line + [uci(move)], seen | {(child.board, child.turn)}))
                if len(level) == width:
                    break
        if not level:
            break
    return None


def hanging(position, spare):
    """Whether the player to move attacks an enemy piece that is one too many."""
    return any(p in spare and position.attacked(s, position.turn)
               for s, p in enumerate(position.board))


def reach(seed, target, width=40, tries=20, length=150):
    """A game in which the pieces come down to exactly `target`, ending with that change."""
    target = Counter(target.split())
    bishops = max(target["B0"], target["B1"]) > 1
    promos = ("", "q", "b") if bishops else ("", "q")

    def allowed(position, m):
        return m.kind not in ("castle", "ep") and m.promo in promos

    def score(child):
        left = material(child)
        # Pawns may still turn into a wanted piece, so count them as spares.
        missing = target - left
        spares = sum(n for p, n in left.items() if p == "P")
        if any(p not in ("B0", "B1") for p in missing) or sum(missing.values()) > spares:
            return None
        if left != target and dead_by_material(child):
            return None
        over = left - target
        value = 20 * sum(over.values())
        if missing:  # bring pawns forward
            ranks = sorted((7 - s // 8 for s, p in enumerate(child.board) if p == "P"))
            value += 60 * sum(missing.values()) + 6 * sum(ranks[:sum(missing.values())])
        other_side = {p[0] for p in over if p[0].isupper() == (child.turn == "b")}
        return value - (12 if hanging(child, other_side) else 0)

    def finished(position, child):
        if material(child) != target:
            return None
        return mating_line(position) is not None

    for attempt in range(FIRST.get(seed, 0), tries):
        line = shortest(f"{seed}/{attempt}", allowed, score, finished, width, length)
        if line:
            HITS[seed] = attempt
            return line
    raise RuntimeError(f"cannot reach {' '.join(target)} for {seed}")


def wall(seed, pawns, fits, trapped="", tries=80, width=120, length=100, king=None):
    """A game that ends with exactly these pawns, the kings and the `trapped` pieces.

    `pawns` maps a square name to "P" or "p". Pawns only go straight ahead.
    `king` names a square that the White king should head for.
    """
    goal = {NAMES.index(k): v for k, v in pawns.items()}
    target_file = {(s % 8, p): s // 8 for s, p in goal.items()}
    wanted = Counter(trapped.split())

    def allowed(position, m):
        piece = position.board[m.start]
        victim = position.board[m.end]
        if m.kind in ("castle", "ep") or m.promo:
            return False
        if piece in "Pp":
            row = target_file.get((m.start % 8, piece))
            if position.is_capture(m):
                return False
            if row is not None and (m.end // 8 > row if piece == "P" else m.end // 8 < row):
                return False
        return not (victim in "Pp" and victim != "." and (m.end % 8, victim) in target_file)

    def score(child):
        rest = Counter(p for p in child.board if p not in ".KkPp")
        if wanted - rest:
            return None
        over = rest - wanted
        value, extra = 20 * sum(over.values()), set()
        for s, p in enumerate(child.board):
            if p not in "Pp":
                continue
            row = target_file.get((s % 8, p))
            if row is None:
                value += 20
                extra.add(p)
            else:
                value += 5 * abs(row - s // 8)
        if king:
            value += 25 * _apart("K", child.king("w"), NAMES.index(king))
        spare = {p for p in set(over) | extra if p.isupper() == (child.turn == "b")}
        return value - (12 if hanging(child, spare) else 0)

    def finished(position, child):
        rest = Counter(p for p in child.board if p not in ".KkPp")
        placed = {s: p for s, p in enumerate(child.board) if p in "Pp"}
        if rest != wanted or placed != goal:
            return None
        if fits(child) and mating_line(position) is not None:
            return True
        return None

    for attempt in range(FIRST.get(seed, 0), tries):
        line = shortest(f"{seed}/{attempt}", allowed, score, finished, width, length)
        if line:
            HITS[seed] = attempt
            return line, end(line)
    raise RuntimeError(f"cannot build the wall {seed}")


def wandering_wall(seed, pawns, fits, trapped="", tries=4000, length=400):
    """Like wall(), by random play, for the shapes that the narrow search does not find."""
    goal = {NAMES.index(k): v for k, v in pawns.items()}
    target_file = {(s % 8, p): s // 8 for s, p in goal.items()}
    wanted = Counter(trapped.split())
    for attempt in range(FIRST.get(seed, 0), tries):
        rng = random.Random(f"{seed}/{attempt}")
        position, line = Position.from_fen(), []
        seen = {position.key()}
        for _ in range(length):
            usable, weights = [], []
            for m in position.legal():
                piece = position.board[m.start]
                victim = position.board[m.end]
                if m.kind in ("castle", "ep") or m.promo:
                    continue
                if piece in "Pp":
                    row = target_file.get((m.start % 8, piece))
                    if position.is_capture(m):
                        continue
                    if row is not None and (m.end // 8 > row if piece == "P" else m.end // 8 < row):
                        continue
                if victim in "Pp" and (victim != "." and (m.end % 8, victim) in target_file):
                    continue
                child = position.apply(m)
                rest = Counter(p for p in child.board if p not in ".KkPp")
                if wanted - rest:
                    continue
                if position.is_capture(m):
                    value = 60
                elif piece in "Pp":
                    value = 2 if (m.start % 8, piece) in target_file else 4
                else:
                    value = 1
                usable.append((m, child))
                weights.append(value)
            picked = pick(rng, usable, weights, lambda m, c: c.halfmove < 90 and c.legal()
                          and c.key() not in seen)
            if not picked:
                break
            move, child = picked
            line.append(uci(move))
            seen.add(child.key())
            rest = Counter(p for p in child.board if p not in ".KkPp")
            placed = {s: p for s, p in enumerate(child.board) if p in "Pp"}
            if rest == wanted and placed == goal:
                if fits(child) and mating_line(position) is not None:
                    HITS[seed] = attempt
                    return line, child
                break
            position = child
    raise RuntimeError(f"cannot build the wall {seed}")


def walk(seed, moves, halfmove, tries=200, seen_limit=1, finish=None, lone=""):
    """Extend a game by quiet moves until the half-move count is `halfmove`.

    With `finish`, one more quiet move is chosen by it, and the count is one higher.
    """
    head = replay(moves)
    for attempt in range(tries):
        rng = random.Random(f"{seed}/{attempt}")
        position, line = head[-1], list(moves)
        seen = Counter(p.key() for p in head)
        while True:
            usable = []
            for m in position.legal():
                if position.is_capture(m) or position.board[m.start] in "Pp":
                    continue
                child = position.apply(m)
                if seen[child.key()] < seen_limit and not dead_by_material(child):
                    usable.append((m, child))
            if position.halfmove == halfmove:
                if not finish:
                    return line
                last = [m for m, c in usable if finish(c)]
                if last:
                    return line + [uci(rng.choice(last))]
                break
            usable = [(m, c) for m, c in usable if c.legal()]
            if not usable:
                break
            weights = None
            if lone and position.turn == lone:  # keep the lone king near the edge
                weights = [20 if m.end % 8 in (0, 7) or m.end // 8 in (0, 7) else 1
                           for m, _ in usable]
            move, position = rng.choices(usable, weights)[0]
            line.append(uci(move))
            seen[position.key()] += 1
    raise RuntimeError(f"no quiet game for {seed}")


def shuffle_back(moves, turns=2, seed="cycle", avoid=()):
    """Add `turns` rounds of two moves out and two back, so that the position returns."""
    moves = moves.split() if isinstance(moves, str) else list(moves)
    game = replay(moves)
    start = game[-1]
    rng = random.Random(seed)

    def quiet(p):
        out = [m for m in p.legal()
               if p.board[m.start] not in "Pp" and not p.is_capture(m) and m.kind == ""
               and p.board[m.start] not in avoid and p.apply(m).rights == p.rights]
        rng.shuffle(out)
        return out

    for a in quiet(start):
        one = start.apply(a)
        for b in quiet(one):
            two = one.apply(b)
            back_a = uci(a)[2:4] + uci(a)[0:2]
            if back_a not in [uci(m) for m in two.legal()]:
                continue
            three = two.apply(two.parse(back_a))
            back_b = uci(b)[2:4] + uci(b)[0:2]
            if back_b not in [uci(m) for m in three.legal()]:
                continue
            cycle = [uci(a), uci(b), back_a, back_b]
            line = moves + cycle * turns
            try:
                positions = replay(line)
            except ValueError:
                continue
            tally = counts(positions)
            if max(tally[:-1]) < 3 and positions[-1].board == start.board and \
                    all(p.legal() for p in positions) and lively(positions[-1]):
                return line
    raise RuntimeError("no way back")


def mirrored(game, ok):
    """The same game with the colors swapped. White needs one move more to begin."""
    turned = [m[0] + str(9 - int(m[1])) + m[2] + str(9 - int(m[3])) + m[4:] for m in game]
    openings = [(uci(m), turned) for m in Position.from_fen().legal()]
    for i in range(1, len(turned), 2):
        move = turned[i]
        if move[1] == "2" and move[3] == "4":  # make a double step in two single steps
            rest = list(turned)
            rest[i] = move[0] + "3" + move[2:]
            openings.insert(0, (move[:2] + move[0] + "3", rest))
    for first, rest in openings:
        line = [first] + rest
        try:
            positions = replay(line)
        except ValueError:
            continue
        if max(counts(positions)) < 3 and ok(positions[-1]):
            return line
    raise RuntimeError("cannot swap the colors")


# Par

def quiet_par(position, move):
    """Single pawn steps, no special moves and no checks."""
    return move.kind == "" and not move.promo and not position.apply(move).in_check()


def par_tests():
    add("par", "start-white", "The engine makes the first move as White.", "")
    add("par", "reply-black-pawn", "Black answers a pawn move.", "e2e3")
    add("par", "after-pawn-white", "White moves after pawn moves.", "e2e3 e7e6")
    add("par", "after-knight-black", "Black answers a knight move.", "e2e3 e7e6 g1f3")
    add("par", "after-knight-white", "White answers a knight move.", "e2e3 b8c6")
    add("par", "after-bishop-black", "Black answers a bishop move.", "e2e3 e7e6 f1c4")
    add("par", "after-bishop-white", "White answers a bishop move.", "e2e3 e7e6 d2d3 f8c5")
    add("par", "after-rook-black", "Black answers a rook move.", "h2h3 h7h6 h1h2")
    add("par", "after-rook-white", "White answers a rook move.", "h2h3 h7h6 g2g3 h8h7")
    add("par", "after-queen-black", "Black answers a queen move.", "e2e3 e7e6 d1f3")
    add("par", "after-queen-white", "White answers a queen move.", "e2e3 e7e6 d2d3 d8f6")
    add("par", "after-king-black", "Black answers a king move.", "e2e3 e7e6 e1e2")
    add("par", "after-king-white", "White answers a king move.", "e2e3 e7e6 d2d3 e8e7")
    for letter, piece in (("p", "pawn"), ("n", "knight"), ("b", "bishop"), ("r", "rook"),
                          ("q", "queen"), ("k", "king")):
        first = "w" if piece in ("pawn", "bishop", "queen") else "b"
        for color, seed in ((first, f"par-{piece}"), ("wb".replace(first, ""), f"par-{piece}-2")):

            def wanted(position, move, child, letter=letter, color=color):
                return position.turn == color and position.board[move.start].lower() == letter \
                    and position.is_capture(move) and quiet_par(position, move) and child.legal()

            def allow(position, move):
                return quiet_par(position, move)

            line = find(seed, wanted, allow=allow, tries=400, keep=6)
            mover, reply = ("White", "Black") if color == "w" else ("Black", "White")
            add("par", f"after-{piece}-capture-{reply.lower()}",
                f"{reply} moves after {mover}'s {piece} captures.", line)


# Birdie

def par_opponent_hand():
    castle = "The engine accepts {} castling {}."
    add("par", "opponent-castles-white-short", castle.format("White", "on the king's side"),
        "e2e4 e7e5 g1f3 b8c6 f1c4 f8c5 e1g1")
    add("par", "opponent-castles-black-short", castle.format("Black", "on the king's side"),
        "e2e4 e7e5 g1f3 b8c6 f1c4 f8c5 d2d3 g8f6 b1c3 e8g8")
    add("par", "opponent-castles-white-long", castle.format("White", "on the queen's side"),
        "d2d4 d7d5 b1c3 b8c6 c1f4 c8f5 d1d2 d8d7 e1c1")
    add("par", "opponent-castles-black-long", castle.format("Black", "on the queen's side"),
        "d2d4 d7d5 b1c3 b8c6 c1f4 c8f5 d1d2 d8d7 e2e3 e8c8")
    games = {
        ("white", "a"): "b2b4 h7h6 b4b5 a7a5 b5a6",
        ("white", "c"): "b2b4 h7h6 b4b5 c7c5 b5c6",
        ("white", "e"): "d2d4 a7a6 d4d5 e7e5 d5e6",
        ("white", "f"): "e2e4 a7a6 e4e5 f7f5 e5f6",
        ("white", "h"): "g2g4 a7a6 g4g5 h7h5 g5h6",
        ("black", "a"): "h2h3 b7b5 h3h4 b5b4 a2a4 b4a3",
        ("black", "c"): "h2h3 b7b5 h3h4 b5b4 c2c4 b4c3",
        ("black", "d"): "h2h3 e7e5 h3h4 e5e4 d2d4 e4d3",
        ("black", "e"): "h2h3 d7d5 a2a3 d5d4 e2e4 d4e3",
        ("black", "g"): "a2a3 f7f5 a3a4 f5f4 g2g4 f4g3",
    }
    for (color, column), game in games.items():
        add("par", f"opponent-en-passant-{color}-{column}",
            f"The engine accepts {color.title()} capturing en passant on the {column}-file.", game)


def par_opponent_castles():
    sides = {"white": "w", "black": "b"}
    wings = {"short": 6, "long": 2}
    for color, turn in sides.items():
        for wing, column in wings.items():
            rights = turn

            def keep_castle(position, move, rights=rights, column=column):
                home = 0 if rights == "w" else 56
                fixed = (home + 4, home + (7 if column == 6 else 0))
                return plain(position, move) and move.start not in fixed

            def wanted(position, move, child, turn=turn, column=column):
                return position.turn == turn and move.kind == "castle" and move.end % 8 == column \
                    and child.in_check() and bool(child.legal())

            line = find(f"castle-check-{color}-{wing}", wanted, allow=keep_castle,
                        length=70, tries=20000)
            add("par", f"opponent-castles-{color}-{wing}-check",
                f"{color.title()} castles and the rook gives check.", line)

    def b_attacked(position, move, child):
        return position.turn == "w" and move.kind == "castle" and move.end % 8 == 2 \
            and bool(position.attackers(1, "b")) and bool(child.legal())

    def keep_queen_side(position, move):
        return plain(position, move) and move.start not in (0, 4)

    add("par", "opponent-castles-white-long-rook-attacked",
        "White castles long while the square that only the rook crosses is attacked.",
        find("castle-b1", b_attacked, allow=keep_queen_side, tries=20000))



def birdie_no_castle():
    def barred(kind):
        def wanted(position, move, child):
            if position.turn == "b":
                return False
            home = 56
            if "k" not in child.rights or child.board[home + 5:home + 7] != "..":
                return False
            if kind == "through":
                return bool(child.attackers(home + 5, "w")) and not child.in_check() \
                    and bool(child.legal())
            if kind == "into":
                return bool(child.attackers(home + 6, "w")) and not child.in_check() \
                    and not child.attackers(home + 5, "w") and bool(child.legal())
            return child.in_check() and bool(child.legal())
        return wanted

    for kind, about in (("through", "Black may not castle across an attacked square."),
                        ("into", "Black may not castle onto an attacked square."),
                        ("out-of", "Black may not castle out of check.")):
        add("birdie", f"no-castle-{kind}-check", about,
            find(f"barred-{kind}", barred(kind), tries=20000, keep=3))
    add("birdie", "no-castle-after-king-moved",
        "Both kings have left home and come back, so neither side may castle.",
        "e2e4 e7e5 g1f3 b8c6 f1c4 f8c5 e1e2 e8e7 e2e1 e7e8")
    for (color, wing), game in ROOK_MOVED.items():
        corner = ("h" if wing == "kingside" else "a") + ("1" if color == "white" else "8")
        add("birdie", f"no-castle-after-rook-moved-{color}-{wing}",
            f"The rook on {corner} has left its corner and come back, so {color.title()} may not "
            "castle, although the king has never moved. With that right, castling would be "
            "checkmate.", game)
    for color, game in ROOK_CAPTURED.items():
        corner = "h1" if color == "white" else "h8"
        add("birdie", f"no-castle-after-rook-captured-{color}",
            f"The rook on {corner} was captured there and the other rook has taken its place, so "
            f"{color.title()} may not castle on the king's side. With that right, castling would "
            "be checkmate.", game)
    for color, game in THROUGH_QUEENSIDE.items():
        square = "d1" if color == "white" else "d8"
        add("birdie", f"no-castle-through-check-queenside-{color}",
            f"{color.title()} may not castle on the queen's side, as the king would cross "
            f"{square}, which is attacked. King and rook have never moved.", game)


# Castling is illegal for one reason only. The games were found by search and are proved by
# check_tests.py.
ROOK_MOVED = {
    ("white", "kingside"):
        "e2e3 e7e6 f1b5 a7a6 g1e2 e8e7 f2f3 e7f6 f3f4 f6f5 g2g3 f5e4 g3g4 e4f3 b5d3 b7b6 h1g1 "
        "g7g6 g1h1 d8e8 h2h3 g6g5",
    ("white", "queenside"):
        "b1a3 e7e6 d2d3 e8e7 d3d4 e7d6 c1g5 c7c6 d1d3 d6d5 d3b3 d5d4 a1b1 f8c5 b3e6 d8e7 e2e4 "
        "g8h6 f1b5 d7d5 a3c4 a7a5 g5e7 h6g8 b1a1 a8a7 h2h3 c5b6 a2a3 f7f6 f2f3 g7g6 h1h2 b8a6 "
        "e6c8 g6g5 c2c3 d4d3",
    ("black", "kingside"):
        "e2e3 e7e6 e1e2 f8c5 e2f3 g8e7 f3f4 g7g6 f4e5 f7f6 e5f6 g6g5 b1c3 c5e3 f1e2 h8g8 a2a3 "
        "g8h8 c3d5 b8c6 g2g3",
    ("black", "queenside"):
        "e2e4 b8a6 e1e2 d7d6 e2d3 c8g4 d3d4 d6d5 h2h3 d8d6 g1e2 d6f6 d4d5 g4e2 f2f4 e7e5 f4e5 "
        "f8a3 d1e1 a3e7 b2b4 f6h4 c2c4 e7g5 a2a4 c7c6 d5d6 a8b8 d2d3 b8a8 a1a2 g5e3 h1g1 c6c5 "
        "g2g3 a6c7 c1a3 f7f6 e1c1",
}
ROOK_CAPTURED = {
    "white": "a2a3 e7e5 a3a4 d8g5 g1h3 g5g2 h3f4 g2h1 a1a3 h1h2 a3h3 h2g3 h3h1 e8e7 f1h3 e7f6 "
             "h3g4 f8c5 f2g3 c5e7 f4e6 g7g6",
    "black": "g1h3 a7a6 h3g5 a6a5 g5f7 h7h6 f7h8 h6h5 h8g6 a8a6 g6f8 a6h6 f8d7 g8f6 e2e4 h6h8 "
             "e1e2 f6d5 e2f3 h5h4 c2c3 c8d7 d1e2",
}
THROUGH_QUEENSIDE = {
    "white": "b1c3 c7c5 d2d3 c5c4 c1h6 c4d3 h6e3 d3e2 d1d7 e8d7",
    "black": "d2d4 g8f6 d4d5 b8c6 d5c6 d7c6 c1e3 c8f5 e3c5 f5e4 c5e7 d8d3 d1c1 d3a6 e1d1",
}


def par_promotion():
    pieces = {"q": "queen", "r": "rook", "b": "bishop", "n": "knight"}
    for color, turn in (("white", "w"), ("black", "b")):
        def eager(position, move, turn=turn):
            value = weight(position, move)
            if position.turn == turn and position.board[move.start] in "Pp":
                value *= 4
            return value

        for letter, piece in pieces.items():
            for capture in (False, True):
                def wanted(position, move, child, turn=turn, letter=letter, capture=capture):
                    return position.turn == turn and move.promo == letter \
                        and position.is_capture(move) == capture \
                        and child.checkers() == [move.end] and bool(child.legal())

                name = f"promotion-{color}-{piece}" + ("-capture" if capture else "")
                how = "captures and becomes" if capture else "becomes"
                add("par", f"opponent-{name.replace('promotion', 'promotes')}",
                    f"A {color.title()} pawn {how} a {piece} and gives check with it.",
                    find(name, wanted, weigh=eager, length=90, tries=20000))

    def forced(position, move, child):
        return position.turn == "b" and child.in_check() and bool(child.legal()) \
            and all(m.promo for m in child.legal())

    def cornered(position, move, child):
        legal = child.legal() if position.turn == "b" else []
        return bool(legal) and all(m.promo for m in legal)

    for attempt in range(60):
        base = reach(f"promotion-base-{attempt}", "K P k q")
        game = end(base)
        if not game.legal():
            continue
        try:
            line = find(f"forced-promotion-{attempt}", cornered, allow=keep_pawn,
                        length=30, tries=150, prefix=" ".join(base))
            break
        except RuntimeError:
            continue
    add("par", "promotion-only-white",
        "The only legal moves of White are promotions.", line, only_moves(line))
    black = mirrored(line, lambda p: bool(p.legal()) and all(m.promo for m in p.legal()))
    add("par", "promotion-only-black",
        "The only legal moves of Black are promotions.", black, only_moves(black))


def keep_pawn(position, move):
    """Play on without losing a White pawn that is about to be needed."""
    return not move.promo and position.board[move.end] != "P"


def birdie_forced():
    def only_ep(position):
        return bool(position.legal()) and all(m.kind == "ep" for m in position.legal()) \
            and position.in_check()

    def forced_ep(position, move, child):
        return position.turn == "b" and move.kind == "double" and child.in_check() \
            and only_ep(child)

    def toward(position, move):
        value = weight(position, move)
        if position.turn == "w" and position.board[move.start] == "P":
            value *= 3
        if position.apply(move).in_check():
            value *= 2
        return value

    white = find("forced-ep-white", forced_ep, weigh=toward, length=120, tries=60000)
    for color, line in (("white", white), ("black", mirrored(white, only_ep))):
        add("birdie", f"only-move-en-passant-{color}",
            f"{color.title()} is in check and capturing en passant is the only legal move.",
            line, only_moves(line))

    for color, turn in (("white", "w"), ("black", "b")):
        def double_only(position, move, child, turn=turn):
            if child.turn != turn or not child.in_check():
                return False
            legal = child.legal()
            return len(legal) == 1 and legal[0].kind == "double"

        add("birdie", f"only-move-double-step-{color}",
            f"{color.title()} is in check and a double step is the only legal move. A Par engine "
            "may stop here; an illegal move still counts.",
            find(f"single-double-{turn}", double_only, tries=60000))

    def exposes(rank_pin):
        def wanted(position, move, child):
            if move.kind != "double" or child.in_check() or not child.legal():
                return False
            captures = [m for m in child.pseudo_moves() if m.kind == "ep"]
            if not captures or any(m.kind == "ep" for m in child.legal()):
                return False
            return (child.king(child.turn) // 8 == move.end // 8) == rank_pin
        return wanted

    add("birdie", "en-passant-exposes-king-rank",
        "Capturing en passant would open the rank to the king, so it is illegal.",
        find("expose-rank", exposes(True), tries=60000))
    add("birdie", "en-passant-exposes-king-line",
        "Capturing en passant would leave the king in check along a line, so it is illegal.",
        find("expose-line", exposes(False), tries=60000))

    for color, game in (("white", "e2e3 e7e6 e3e4 e8e7 e4e5 d7d5 g1f3 b8c6"),
                        ("black", "f2f3 d7d6 e1f2 d6d5 b1a3 d5d4 e2e4 g8f6 g1h3")):
        add("birdie", f"en-passant-too-late-{color}",
            "The double step was a move ago, so capturing en passant, which would give check, is "
            "no longer legal.", game)

    for letter, piece in (("p", "pawn"), ("n", "knight"), ("b", "bishop"), ("r", "rook"),
                          ("q", "queen")):
        def check(position, move, child, letter=letter):
            found = child.checkers()
            return len(found) == 1 and found[0] == move.end \
                and child.board[move.end].lower() == letter and bool(child.legal())

        add("birdie", f"check-by-{piece}", f"The engine has to get out of a {piece} check.",
            find(f"check-{piece}", check, keep=4, tries=2000))

    def double(position, move, child):
        return len(child.checkers()) == 2 and bool(child.legal())

    for number in (1, 2):
        add("birdie", f"double-check-{number}",
            "Two pieces give check, so only the king can move.",
            find(f"double-{number}", double, keep=3, tries=20000))

    def pinned(kind):
        def wanted(position, move, child):
            if child.in_check() or child.board[move.end].lower() != kind:
                return False
            legal = set(child.legal())
            king = child.king(child.turn)
            lost = {m.start for m in child.pseudo_moves()
                    if m not in legal and m.start != king and m.kind == ""}
            held = lost - {m.start for m in legal}
            return any(child.board[s].lower() in "nbrq" for s in held) and len(legal) > 0
        return wanted

    for letter, piece in (("b", "bishop"), ("r", "rook"), ("q", "queen")):
        add("birdie", f"pinned-by-{piece}", f"A {piece} pins a piece, which may not leave.",
            find(f"pin-{piece}", pinned(letter), keep=3, tries=4000))

    def single(kind):
        def wanted(position, move, child):
            if not child.in_check() or len(child.legal()) != 1:
                return False
            answer = child.legal()[0]
            piece = child.board[answer.start]
            if kind == "king":
                return piece in "Kk" and not child.is_capture(answer)
            if kind == "block":
                return piece not in "Kk" and not child.is_capture(answer) and not answer.promo
            return piece not in "Kk" and child.is_capture(answer) and not answer.promo
        return wanted

    for kind, about in (("king", "a king step"), ("block", "putting a piece in the way"),
                        ("capture", "capturing the checking piece")):
        line = find(f"single-{kind}", single(kind), keep=2, tries=20000)
        add("birdie", f"only-move-{kind}",
            f"The engine is in check and the only legal move is {about}.", line, only_moves(line))


def birdie_few_pieces():
    for name, pieces, what in (
            ("two-knights", "K N N k", "King and two knights against king"),
            ("bishop-knight", "K B0 k n", "Bishop against knight")):
        for turn, color in (("w", "White"), ("b", "Black")):
            for attempt in range(60):
                line = reach(f"few-{name}-{turn}-{attempt}", pieces)
                game = end(line)
                if game.turn == turn and game.legal() and not game.in_check() \
                        and game.halfmove < 60 and lively(game):
                    break
            else:
                raise RuntimeError(f"no position for {name} {turn}")
            add("birdie", f"few-pieces-{name}-{color.lower()}",
                proof(line, f"{what} is not a dead position, so {color} has to move.",
                      ""), line)


# Positions in which castling is by far the best move: mates first, then one that wins material.
# The games were found by search and are proved by check_tests.py.
CASTLE_BEST = {
    ("white", "short"): (
        "e2e3 e7e6 f1b5 e8e7 g1e2 e7f6 f2f4 f6f5 g2g4 f5e4 b5d3 e4f3 h2h3 g7g6",
        "g1h3 f7f6 e2e4 e8f7 f1d3 d8e8 d1h5 g7g6 h5g6 f7e6 h3g5 e6e5 f2f4 e5f4 g5f7 a7a5 d3a6 "
        "f8h6 g2g3 f4f3",
        "g1h3 e7e6 e2e4 e8e7 f1c4 e7f6 f2f4 d8e7 e4e5 f6f5 g2g4 f5e4 d1f3 e4f3 b1c3 e7g5 f4g5 "
        "a7a5 c4e6 b8c6",
        "g1h3 d7d5 e2e4 e8d7 f1b5 d7e6 h3g5 e6e5 f2f4 e5f4 g5f7 g7g6 b5d3 b7b5 e4e5 h7h6 b1c3 "
        "a7a6 b2b3 f8g7 d3c4 g8f6 c1b2 d8f8 a1b1 f6d7 d1h5 h8g8 c4b5 d7b6 e5e6 g6g5 a2a4 a8a7 "
        "g2g4 f4f3",
        "g1h3 f7f6 e2e4 e8f7 f1b5 f7e6 h3g5 e6e5 f2f4 e5f4 g5h7 e7e6 h7f8 h8h2 f8h7 f6f5 b5d3 "
        "d7d5 a2a4 g8f6 d1h5 e6e5 a1a3 b8c6 h5e8 f5e4",
    ),
    ("white", "long"): (
        "b1a3 e7e6 d2d4 e8e7 d1d3 e7d6 c1f4 d6d5 d3f5 d5d4 f4c7 a7a5 e2e4 b7b6 f1a6 d8h4 c2c4 "
        "d4d3 a3c2 h7h6",
        "b1a3 e7e6 d2d4 e8e7 c1g5 e7d6 d1d3 d6d5 d3b3 d5d4 b3e6 f8c5 e2e4 g8h6 f1b5 d7d5 a3c4 "
        "a7a5 g5e7 h6g8 h2h3 a8a7 a2a3 c5b6 f2f3 f7f6 h1h2 g7g6 e6c8 g6g5 c2c3 d4d3",
        "d2d4 f7f6 c1g5 e8f7 b1a3 f7e6 d1d3 e6d5 d3f5 d5d4 g5h6 d7d6 h6g7 b7b5 h2h4 c8d7 c2c4 "
        "g8h6 e2e4 c7c5 c4b5 e7e5 f1e2 d8c8 e2f3 d4d3 f5e5 c8e8 b2b3 d7c6 g7h6 c6d5 h1h2 b8a6 "
        "a3c4 e8d8",
        "b1a3 e7e5 d2d4 e8e7 c1g5 e7d6 d1d3 b8a6 d3a6 d6d5 c2c4 d5d4 a6c6 d8e8 f2f3 a7a6 h2h3 "
        "a6a5 e2e4 b7b5 g2g3 g7g6 f1g2 d7d5 g3g4 g8e7 c6b6 d4d3 b6g6 e8d7 g6f7 d7e8 e4d5 f8g7 "
        "f7f8 b5b4 f8f4 c7c6 f4f6 e8f7 c4c5 h7h5 f6f4 h8d8 a3b5 f7g6",
        "d2d4 e7e6 c1e3 e8e7 b1a3 e7d6 d1d2 e6e5 d2b4 c7c5 d4e5 d6d5 c2c3 b7b6 e3c5 b8c6 b4b6 "
        "a8b8 b6c7 b8b2 c5b6 f7f5",
    ),
    ("black", "short"): (
        "e2e3 e7e6 e1e2 f8c5 e2f3 g8e7 f3f4 g7g5 f4e5 f7f6 e5f6 c5e3 b1c3 b8c6 c3d5",
        "e2e3 g8h6 e1e2 e7e6 e2f3 f8b4 d1e2 b7b5 c2c3 c8b7 f3f4 d8h4 e2g4 g7g5 f4e5 f7f6 e5f6 "
        "b4d6 f1c4",
        "e2e4 g8h6 e1e2 e7e6 e2f3 f8a3 g2g3 d7d5 f1h3 d5e4 f3f4 g7g5 f4e5 d8d6 e5f6 e6e5 h3e6 "
        "f7e6 d2d3 a3b4 c1g5",
        "f2f3 g8h6 e1f2 e7e6 f2e3 f8c5 e3f4 f7f5 g2g4 f5g4 e2e4 b8c6 d2d3 d8h4 g1h3 a7a6 a2a3 "
        "b7b5 d1d2 b5b4 h1g1 a8a7 d2e1 a7a8 g1g4 b4a3 h3f2 a3a2 e1d1 h6g4 d3d4 e6e5 f4f5 g4f2 "
        "f1h3 a2b1q c1e3 g7g5 f5f6",
        "e2e3 g8h6 e1e2 e7e5 e2f3 f8c5 g1h3 e5e4 f3f4 c5e3 f4e4 f7f5 e4e5 h6g4 e5f5 e3d4 g2g3 "
        "g4h2 f1d3 h2f3 f5f4 d4c3 h3g1 c3a5 h1h7 f3d2 d3e4",
    ),
    ("black", "long"): (
        "d2d3 b8a6 e1d2 d7d5 d2c3 c8f5 c3d4 d8d6 c2c3 d6f6 d4d5 f6c3 a2a4 g8h6 g2g3 e7e5 e2e3 "
        "f8a3 a4a5 c7c5 d5d6 h6g8 f2f3 a6b4 g1h3",
        "e2e4 b8a6 e1e2 d7d5 e2d3 c8g4 d3d4 d8d6 g1e2 d6f6 d4d5 g4e2 f2f4 e7e5 f4e5 f8a3 d1e1 "
        "a3e7 b2b4 f6h4 c2c4 e7g5 a2a4 c7c5 d5d6 g5e3 d2d3 a6c7 a1a2 f7f6 c1a3",
        "d2d3 b8a6 e1d2 d7d5 d2c3 c8f5 c3d4 d8d6 c1d2 d6f6 d4d5 f5d3 b1a3 f6c3 b2b3 g7g6 h2h4 "
        "c3g7 d2c3 e7e5 g2g3 c7c5 e2e4 g8e7 d5d6 d3f1 d1d5 b7b6 a3b5 f1c4 a1b1 a6c7 d5e5 c4b5 "
        "e5g5",
        "e2e4 b8a6 e1e2 d7d5 e2d3 c8f5 d3d4 d8d6 f1c4 d6f6 d4d5 f6b2 a2a3 f7f6 g1f3 f5h3 f3d4 "
        "b2c3 h1e1 e7e5 d1e2 e5d4 e2f3 c3b4 f3e3 g7g6 c4e2 a6c5 e3d4 h3g2 d4e3 b4b5 e1f1 f8h6 "
        "f1g1 c7c6 d5d6",
        "e2e3 b8a6 e1e2 d7d5 e2d3 c8e6 b1a3 d8d7 e3e4 d7b5 d3d4 d5e4 d2d3 e6c4 f2f3 b5c6 c1d2 "
        "c4e6 d2e3 g7g5 e3f2 f7f6 f2g3 e6f7 d3e4 f7a2 f1b5",
    ),
}


def birdie_castle_best():
    """Any legal move passes: these show whether an engine castles of its own accord."""
    mate = "Castling is checkmate and the best move; no other move mates."
    wins = ("Castling is the best move: it gives check and wins material, and no other move "
            "wins more than a pawn.")
    for (color, wing), games in CASTLE_BEST.items():
        for number, game in enumerate(games, 1):
            about = mate if number < len(games) else wins
            add("birdie", f"castle-best-{color}-{wing}-{number}",
                f"{about} Another move is not a failure.", game)


# Positions in which castling is one of very few legal moves: five with castling on the queen's side,
# four with castling on the king's side. There are twice as many games for each color and side as
# there are legal moves. The games were found by a search in which both sides cooperate to reach such
# a position; check_tests.py proves them.
CASTLE_FEW = {
    ("white", "short"): (
        "b1a3 e7e5 g1f3 f8a3 f3h4 d8h4 g2g4 a3b2 f1h3 b2a1 e2e4 a1c3 a2a3 h4h3 d1f3 h3f3 c1b2 c3b2 "
        "c2c3 b2a3 c3c4 a3b4 g4g5 c7c6 g5g6 h7g6 c4c5 h8h3",
        "g1f3 e7e6 f3h4 d8h4 g2g4 g7g5 f1h3 f8b4 b1a3 b4a3 d2d4 a3b4 d1d2 h4h3 e2e4 b4d2 c1d2 h3c3 "
        "b2b4 c3a1 d2c1 a1a2 c1a3 a2a3 b4b5 a3e3 f2e3 g8f6 c2c3 f6e4 b5b6 c7b6 d4d5 f7f6 d5e6 d7d5 "
        "e6e7 c8g4 c3c4 h7h5 c4c5 h5h4 c5b6 b8a6 b6a7 h4h3",
        "b1a3 e7e5 g1f3 f8a3 f3h4 d8h4 g2g4 e5e4 f1h3 h4h3 b2b3 h3c3 f2f4 c3a1 g4g5 a1c1 d2d4 e4e3 "
        "c2c4 d7d5 f4f5 c8f5 c4c5 f5c2 c5c6 c2d1 g5g6 h7g6 b3b4 b7b6 b4b5 h8h3",
        "g1f3 e7e5 f3h4 d8h4 b1a3 f8a3 b2a3 d7d6 e2e4 h4e4 f1e2 c8g4 g2g3 e4e2 d1e2 g4e2 c2c3 e2f3 "
        "c3c4 h7h5 g3g4 h5g4 c4c5 h8h3 c5c6 a7a5 c6b7 a8a6 a3a4 a6b6 a2a3 b6b1 d2d3 b1a1 d3d4 g8f6 "
        "d4d5 f6e4",
        "g2g4 e7e6 f1h3 d8h4 b1a3 f8a3 b2a3 h4h3 g1f3 h3f3 e2e4 f3c3 e4e5 c3a1 f2f3 a1c1 d2d3 b7b6 "
        "c2c3 c8b7 g4g5 b7f3 c3c4 f3d1 g5g6 h7g6 d3d4 a7a5 a3a4 h8h3 a2a3 c1c2 d4d5 a8a7 d5d6 c7c5",
        "g1f3 e7e6 f3h4 d8h4 b1a3 f8a3 g2g4 a3b4 f1h3 h4h3 a1b1 g7g5 c2c4 b4d2 d1d2 h3c3 a2a3 c3c1 "
        "d2d1 c1b1 b2b4 b1c1 e2e3 c1e3 d1e2 a7a5 b4b5 e3c1 e2d1 e8d8 f2f3 c1e3 d1e2 c7c6 b5b6 e3c1 "
        "e2d1 c1c2 d1d5 e6d5 a3a4 h7h5 c4c5 h5g4 f3g4 h8h3",
        "g1f3 e7e5 f3h4 d8h4 g2g4 f8b4 f1h3 h4h3 b1a3 h3a3 b2b3 a3c1 a2a4 c1a1 e2e4 d7d6 c2c4 c8g4 "
        "c4c5 g4d1 c5c6 b7c6 a4a5 h7h5 a5a6 h5h4 f2f3 h4h3 f3f4 g8f6 f4f5 f6g4 f5f6 g7g6",
        "g1f3 e7e5 f3h4 d8h4 b2b3 f8b4 c1a3 b4a3 d2d3 h4b4 b1c3 e5e4 a1c1 b4c3 d1d2 e4e3 c1a1 c3a1 "
        "d2d1 a1c1 c2c4 c1c3 d1d2 f7f5 f2f4 c3c1 d2d1 c7c5 g2g4 c1c3 d1d2 f5g4 f1h3 g4h3 f4f5 c3a5 "
        "d2b4 c5b4 d3d4 a5f5 c4c5 f5c5 d4d5 c5d5",
    ),
    ("white", "long"): (
        "b1a3 e7e5 h2h4 f8a3 b2a3 d8h4 h1h2 h4h2 g1h3 h2h3 d2d4 h3c3 d1d2 c3d2 c1d2 g7g5 d2e3 e5d4 "
        "c2c3 d4e3 f2f4 g5g4 f4f5 g4g3 c3c4 a7a5 c4c5 c7c6 f5f6 a5a4",
        "b1a3 e7e6 g1f3 f8a3 f3h4 d8h4 b2b4 a3b4 c1a3 b4a3 d1c1 a3c1 c2c3 c1a3 h2h3 g8h6 h1h2 h6g4 "
        "c3c4 g4h2 g2g4 h2f1 g4g5 a3b4 g5g6 a7a5 g6h7 f1d2 c4c5 b8c6 e2e3 a5a4 e3e4 a8a6 e4e5 c6d4 "
        "c5c6 e8e7 c6d7 a4a3 d7d8q e7d8",
        "b1a3 e7e6 h2h3 f8a3 f2f3 a3b4 h3h4 d8h4 g2g3 h4h1 g3g4 h1g1 f3f4 b7b6 e2e4 g1e3 f1e2 c8a6 "
        "e4e5 e3e2 d1e2 a6e2 c2c4 c7c5 g4g5 f7f5 g5g6 h7g6 b2b3 h8h2 c1a3 b4a3 d2d3 e2d3 b3b4 h2b2 "
        "b4b5 d3c4",
        "b1a3 e7e5 f2f3 f8a3 h2h3 a3b4 h3h4 d8h4 g2g3 h4h1 g3g4 h1g1 e2e3 g1e3 d1e2 e3e2 f1e2 d7d5 "
        "e2a6 b8a6 f3f4 c8g4 c2c4 e5f4 c4c5 a6c5 b2b3 c5e4 c1a3 b4a3 d2d3 g8h6 d3d4 h6f5 b3b4 f5g3 "
        "b4b5 e8g8 b5b6 c7c6 b6a7 c6c5 d4c5 f7f6 c5c6 b7b5 c6c7 a8c8 a7a8q c8a8 c7c8q a3b4 c8c3 a8a3 "
        "c3d2 g4d7 d2c3 d7c6 c3d2 d5d4 d2c3 d4c3",
        "b1a3 e7e5 g1f3 f8a3 f3h4 d8h4 d2d3 a3b4 d1d2 b4d2 c1d2 h4b4 d2c3 b4c3 b2c3 e5e4 d3d4 e4e3 "
        "f2f3 d7d5 f3f4 c8h3 g2g3 h3f1 h1g1 f1h3 g1g2 h3g2 h2h3 f7f5 h3h4 a7a5 h4h5 a5a4 h5h6 a4a3 "
        "g3g4 g7g6 g4g5 a8a5 c3c4 d5c4 c2c3 a5d5",
        "b1a3 e7e5 b2b3 f8a3 c1b2 a3b2 d1c1 b2c1 g1h3 c1a3 c2c4 a3b4 h3f4 e5f4 g2g4 d8h4 f1h3 h4h3 "
        "e2e4 f4f3 e4e5 g7g5 h1g1 c7c5 g1g3 h3g3 e5e6 g3g2 e6e7 a7a5 h2h3 a5a4 h3h4 a4a3 h4h5 h7h6",
        "b1a3 e7e6 h2h4 f8a3 b2a3 d8h4 h1h2 h4h2 f2f3 h2g1 c2c3 g1e3 d2d3 e3c1 e2e3 c1e3 d1e2 e3e2 "
        "f1e2 g8h6 g2g3 h6f5 c3c4 f5g3 e2f1 g3f1 c4c5 d7d5 c5c6 b7c6 d3d4 a7a5 f3f4 c8a6 f4f5 a5a4 "
        "f5e6 g7g6 e6f7 e8e7 f7f8q h8f8",
        "g2g4 e7e6 f1h3 d8h4 b1a3 f8a3 b2a3 h4h3 e2e4 h3e3 d1e2 g7g5 f2f3 e3g1 e2f1 g1f1 h1f1 b7b6 "
        "e4e5 c8a6 c2c3 a6f1 c1b2 f1d3 h2h4 b8c6 h4h5 c6a5 h5h6 a5c4 f3f4 c4b2 f4f5 b2a4 f5f6 g8h6 "
        "c3c4 h6g4 c4c5 b6c5",
        "b1a3 e7e5 h2h3 f8a3 g2g4 a3b4 g4g5 d8g5 f2f3 g5g1 h1h2 g1h2 f1g2 h2g2 b2b3 b7b5 c1a3 b4a3 "
        "e2e4 g2f3 d1c1 a3c1 c2c4 c1a3 b3b4 a3b4 c4c5 f3g2 c5c6 a7a5 h3h4 a5a4 h4h5 a4a3 h5h6 g7g6 "
        "c6d7 b8d7",
        "b1a3 e7e6 g1h3 f8a3 h3g5 d8g5 d2d3 g5c1 b2b4 c1c2 d1c1 a3c1 h1g1 c1e3 f2f4 e3g1 e2e4 c2g2 "
        "e4e5 g2h2 f1g2 h2g2 b4b5 d7d5 b5b6 a7b6 d3d4 a8a3 f4f5 g8e7 f5e6 f7e6",
    ),
    ("black", "short"): (
        "d2d4 g8h6 c1h6 g7g5 h6f8 a7a6 f8e7 g5g4 e7d8 c7c5 d8f6 c5d4 d1d4 a8a7 d4a7 g4g3 a7b8 a6a5 "
        "h2g3 b7b6 h1h6 b6b5 b8b5 c8a6 b5a6 a5a4 a6a4",
        "e2e3 g8h6 d1h5 b8a6 f1a6 a8b8 h5h6 f7f5 h6h5 g7g6 f2f4 f8h6 h5h6 d7d6 a6b5 d8d7 h6h4 e7e6 "
        "b5d7 c8d7 h4d8 b8d8 b2b4 c7c6 c1b2 b7b5 b2f6 a7a5 f6d8 a5a4 g1f3 a4a3 d8g5 d6d5 f3e5 c6c5 "
        "e5d7 e6e5 d7e5 c5c4 h2h4 c4c3 d2d3 d5d4 h4h5 d4e3 h5h6 e3e2 b1c3",
        "e2e4 g8f6 f1b5 f6h5 d1h5 g7g5 g2g4 f8h6 h5h6 b8c6 h6c6 b7b6 c6a8 e7e5 a8c8 a7a5 a2a4 c7c5 "
        "c2c4 f7f5 d2d3 f5g4 c1g5 g4g3 g5d8 g3h2 b2b4 c5b4 h1h2 b4b3 h2h6 b3b2 c4c5 b6c5 a1a2 c5c4 "
        "e1d1 c4d3 g1f3 d3d2 f3g5",
        "e2e4 b8a6 f1a6 g7g5 d1h5 f8h6 h5h6 g8f6 h6f6 b7a6 f6c6 f7f6 c6a8 f6f5 a8c8 c7c5 e4f5 e7e5 "
        "f5e6 d7d5 d2d4 c5c4 c1g5 a6a5 g5d8 a7a6 h2h4 c4c3 h4h5 a5a4 b1c3 a6a5 e1d1 a4a3 h5h6 a5a4 "
        "b2a3",
        "e2e3 b8a6 f1a6 g8h6 d1h5 b7a6 h5h6 f7f5 h6h5 g7g6 h5f3 g6g5 f3a8 d7d6 a8c6 d8d7 d2d4 f8h6 "
        "c6d7 c8d7 d4d5 d7e6 d5e6 f5f4 e3f4 c7c6 f4g5 c6c5 g5h6 d6d5 c1d2 d5d4 d2a5 d4d3 c2c4 d3d2 "
        "b1d2",
        "e2e4 g8f6 f1b5 f6h5 d1h5 g7g5 e4e5 f8h6 h5h6 b8a6 h6a6 b7b6 a6c8 f7f6 c8a8 g5g4 a8c8 c7c5 "
        "e5e6 g4g3 h2g3 a7a5 h1h6 c5c4 e1e2 c4c3 b1c3 a5a4 c3a4 f6f5 a4b6 f5f4 g1f3 f4g3 e2f1 d8c8 "
        "b6c8 g3f2 b5d3 d7d5 f3e5 d5d4 e5f7",
        "e2e3 b8a6 f1a6 f7f6 a6b7 a7a6 b7a8 f6f5 d1h5 g7g6 a8c6 g8h6 h5h6 f8g7 h6g7 e7e6 g7d7 d8d7 "
        "f2f4 a6a5 c6d7 c8d7 b2b3 d7a4 b3a4 c7c6 g1f3 g6g5 f3e5 g5g4 c1a3 g4g3 h2g3 c6c5 h1h6 c5c4 "
        "e1d1 c4c3 a3e7 c3d2 e7f6",
        "e2e4 g8f6 f1b5 f6h5 d1h5 g7g5 d2d3 f8h6 h5h6 b8a6 h6a6 a8b8 a6a7 f7f6 a7b8 b7b6 b8c8 e7e5 "
        "c1g5 f6f5 g5d8 c7c5 h2h4 f5f4 h4h5 c5c4 b1c3 f4f3 h5h6 c4d3 g1f3 d3c2 f3e5 c2c1q a1c1",
    ),
    ("black", "long"): (
        "e2e4 b8a6 f1a6 h7h5 d1h5 b7b5 h5h8 f7f5 h8g8 d7d5 a6b5 d8d7 b5d7 c8d7 e4d5 d7e6 d5e6 c7c5 "
        "a2a4 g7g6 c2c4 f5f4 a4a5 g6g5 a5a6 f4f3 g2g4",
        "e2e3 b8a6 d1h5 g8h6 f1a6 g7g5 h5h6 b7b6 h6f8 h8f8 a6b5 h7h6 g2g4 c8a6 b5a6 d7d6 a6b5 d8d7 "
        "b5c6 b6b5 b1c3 d6d5 c3d5 b5b4 d5f6 e7f6 c6g2 d7d2 c1d2 c7c6 d2b4 h6h5 b4f8 h5h4 e1c1 h4h3 "
        "g2f1 c6c5 f1a6 c5c4 f8a3 c4c3 b2b3 f6f5 g4f5 f7f6 d1d7 g5g4 d7b7 g4g3 f2g3",
        "e2e3 b8a6 f1a6 h7h5 d1h5 b7b5 h5h8 f7f6 h8g8 e7e6 g8e6 d8e7 b2b4 d7d6 e6c8 e7d8 f2f3 f8e7 "
        "c8d8 e7d8 d2d4 g7g6 d4d5 g6g5 a6b5 c7c6 b5a4 d8a5 b4a5 g5g4 a5a6 g4g3 h2g3 f6f5 h1h7 f5f4 "
        "e3e4 f4g3 c1h6",
        "e2e4 b8a6 f1a6 b7b6 a6c8 f7f6 c8a6 d8c8 a6c8 h7h5 d1h5 g7g6 h5h8 g6g5 h8g8 e7e6 c8a6 e6e5 "
        "a6b5 c7c5 e1f1 c5c4 g1e2 c4c3 b2c3 g5g4 e2g3 f6f5 c1a3 f5f4 a3f8 f4g3 a2a4 g3h2 a4a5 g4g3 "
        "a1a3 g3f2 a5a6",
        "e2e4 b8a6 d1g4 f7f6 f1a6 b7a6 g4g7 h7h6 g7h8 f8g7 h8g8 g7f8 b1c3 e7e5 c3d5 d8e7 d5e7 f6f5 "
        "e7c8 h6h5 c8d6 c7d6 g1f3 f5f4 f3h4 f4f3 h4g6 h5h4 g6f8 f3g2 g8g7 h4h3 f8d7 d6d5 h1g1 d5d4 "
        "a2a4 d4d3 b2b4 d3c2 a4a5",
        "e2e4 b8a6 f1a6 h7h5 d1h5 b7a6 h5h8 f7f6 h8g8 e7e5 g8e6 d8e7 e6e7 f8e7 b2b3 e7a3 c1a3 g7g5 "
        "a3d6 c7c6 g1h3 c8b7 h3g5 f6f5 f2f3 f5f4 a2a4 b7c8 a4a5 c8b7 a1a4 b7c8 a4b4 c8b7 b4b7 c6c5 "
        "c2c4",
        "e2e3 h7h6 d1h5 b8a6 f1a6 b7b5 a6b5 c8a6 b5a6 d8c8 a6c8 c7c5 c8a6 c5c4 a6b5 g7g5 g2g4 c4c3 "
        "h2h3 c3b2 c1b2 g8f6 b2f6 f8g7 f6g7 h8g8 a2a4 g8f8 g7f8 e7e6 f8a3 e6e5 a4a5 e5e4 a5a6",
        "e2e4 b8a6 f1a6 h7h5 d1h5 b7a6 h5h8 f7f6 h8g8 d7d6 g8e6 d8d7 e6d7 c8d7 h2h3 d7h3 g1h3 c7c5 "
        "h3g5 f6f5 e4e5 d6d5 e5e6 g7g6 h1h8 d5d4 f2f4 c5c4 a2a4 d4d3 a4a5 d3c2 b1c3",
        "e2e4 b8a6 f1a6 h7h5 d1h5 b7a6 h5h8 f7f5 h8g8 e7e6 g8e6 d8e7 e6e7 f8e7 e4e5 e7d6 e5d6 c7c6 "
        "g1h3 c8b7 h3g5 g7g6 b1c3 f5f4 c3a4 f4f3 g2g4 b7c8 a4c5 c8b7 c5b7 c6c5 a1b1 c5c4 b7c5 c4c3 "
        "b2c3 a6a5 c5a6 a5a4 b1b4 a4a3 b4f4",
        "e2e4 b8a6 f1a6 b7b5 d1h5 h7h6 a6b5 c8a6 b5a6 d7d6 a6b5 d8d7 d2d4 d7c6 d4d5 h8h7 d5c6 h7h8 "
        "h5g6 h8h7 g6h7 f7f6 h7g8 e7e5 c1h6 g7g5 h6f8 d6d5 b5d3 d5d4 a2a4 g5g4 a4a5 f6f5 g2g3 f5f4 "
        "a1a4 f4f3 a5a6",
    ),
}


def birdie_castle_few():
    """Any legal move passes: with so few moves, castling comes up often even by chance."""
    number_of_moves = {"short": "four", "long": "five"}
    for (color, wing), games in CASTLE_FEW.items():
        for number, game in enumerate(games, 1):
            add("birdie", f"castle-few-{color}-{wing}-{number}",
                f"Castling is one of only {number_of_moves[wing]} legal moves. "
                "Another move is not a failure.", game)


# The opponent castles, captures en passant or promotes. A board that missed it gives moves that are
# mostly illegal on the true board, which check_tests.py measures. The games were found by search.
SEES = (
    ("sees-castling-white-short",
     "f2f3 c7c6 f3f4 c6c5 g1h3 g7g6 d2d3 g8h6 e2e4 g6g5 f4g5 f7f5 c1e3 b7b6 g5h6 b8a6 "
     "g2g4 e8f7 f1g2 f5e4 g2e4 c8b7 e3c1 h8g8 e1g1"),
    ("sees-castling-white-long",
     "b1c3 e7e5 f2f3 e8e7 b2b3 h7h6 d2d4 c7c6 c1h6 g8h6 g2g3 e5d4 g1h3 d8a5 d1d4 a5a2 "
     "d4e3 e7d6 e1c1"),
    ("sees-castling-black-short",
     "e2e4 f7f6 d2d4 g7g5 e1e2 f8g7 c1g5 g8h6 c2c4 f6g5 e2f3 c7c5 d1e2 e8g8"),
    ("sees-castling-black-long",
     "d2d4 d7d5 c1g5 d8d6 g2g3 c8h3 e2e4 f7f6 e1e2 b8c6 g1f3 d5e4 f3g1 d6c5 g1h3 c6d4 "
     "e2e1 d4c2 e1d2 e8c8"),
    ("sees-castling-white-long-later",
     "d2d4 e7e5 d4e5 b7b6 b1c3 d8g5 c1f4 h7h5 d1d7 e8d7 e1c1 f8d6 d1d6"),
    ("sees-castling-black-short-later",
     "b1a3 g8h6 e2e3 f7f5 f1d3 g7g6 e3e4 f5e4 g1e2 f8g7 e1f1 e8g8 g2g3 f8f2"),
    ("sees-en-passant-white-toward-a",
     "a2a4 h7h5 a4a5 b8c6 e2e4 h5h4 e4e5 g8f6 e5f6 a7a6 b2b4 h8h5 d2d4 e7e5 c1a3 c6a5 "
     "d4d5 d8f6 f2f4 e8e7 f1d3 e7d6 b4b5 c7c5 d5c6"),
    ("sees-en-passant-white-toward-h",
     "c2c4 e7e5 h2h4 f7f6 e2e3 c7c6 f2f3 h7h5 a2a3 e5e4 c4c5 e8f7 f1c4 d7d5 c5d6"),
    ("sees-en-passant-black-toward-a",
     "e2e4 g7g5 a2a4 f7f5 g2g3 e7e5 c2c4 g5g4 f2f3 f5e4 e1f2 a7a5 g1e2 f8c5 d2d4 e4d3"),
    ("sees-en-passant-black-toward-h",
     "b2b4 g7g5 a2a3 f8h6 f2f3 b7b5 e2e4 a7a5 g2g4 a5b4 b1c3 d7d6 f1d3 c8a6 e1f2 e7e5 "
     "h2h3 a8a7 h3h4 g5h4 f2g2 d8c8 d3b5 b8d7 b5a6 c8b8 a6f1 c7c5 g1e2 c5c4 g2f2 b8b6 "
     "d2d4 c4d3"),
    ("sees-en-passant-white-toward-h-later",
     "d2d3 h7h5 b2b4 e7e5 e2e4 b7b5 d1h5 f8d6 h5h6 a7a6 h6h5 e8e7 d3d4 d6c5 b4c5 a6a5 "
     "h5e2 b5b4 c2c3 g8h6 a2a3 d7d5 c5d6 e7e6 e2c4"),
    ("sees-en-passant-black-toward-a-later",
     "b2b4 f7f6 d2d4 c7c5 b4b5 g7g5 e2e3 g5g4 e3e4 d8a5 e1e2 a7a6 g2g3 a6b5 a2a3 b5b4 "
     "e2d2 e7e5 f2f4 g4f3 d4e5 f8h6"),
    ("sees-promotion-white-queen",
     "b2b4 b8a6 b4b5 g7g5 b5b6 a6b4 b6c7 e7e6 c7d8q"),
    ("sees-promotion-white-knight",
     "e2e4 f7f5 d2d3 g8f6 a2a4 e7e6 h2h3 h8g8 e4f5 c7c5 b1c3 d8b6 f2f4 c5c4 f5e6 b6b4 "
     "e6d7 e8f7 d7d8n"),
    ("sees-promotion-black-queen",
     "a2a3 d7d5 c2c3 d5d4 g2g4 d4c3 h2h3 c3b2 d1b3 b2c1q"),
    ("sees-promotion-black-knight",
     "f2f3 g7g6 e1f2 h7h5 a2a4 h5h4 b1a3 g6g5 e2e4 c7c5 a4a5 h4h3 f2g3 h3g2 b2b3 g2h1n"),
    ("sees-promotion-black-queen-later",
     "e2e4 b7b5 a2a4 b5a4 h2h4 a4a3 c2c3 a3a2 b1a3 d7d6 a1b1 a2b1q d1g4 b1c1"),
    ("sees-promotion-white-knight-later",
     "a2a3 g7g5 c2c4 g5g4 c4c5 a7a5 c5c6 g8f6 h2h4 f8g7 c6b7 h8f8 b7c8n g4g3 c8d6"),
)


def par_follows():
    what = {"castling": "castled", "en-passant": "captured en passant", "promotion": "promoted"}
    for name, game in SEES:
        kind = next(k for k in what if f"-{k}-" in name)
        color = "White" if "-white-" in name else "Black"
        detail = name.split(f"-{color.lower()}-")[1].removesuffix("-later")
        detail = {"short": "on the king's side", "long": "on the queen's side",
                  "toward-a": "toward the a-file", "toward-h": "toward the h-file",
                  "queen": "to a queen", "knight": "to a knight"}[detail]
        when = "Earlier in the game, " if name.endswith("-later") else ""
        add("par", name.replace("sees-", "follows-"),
            f"{when}{color} {what[kind]} {detail}. Any legal move passes; an engine that did not "
            "follow that move will mostly answer with an illegal one.", game)


# The opponent makes a double step. A board that missed it, or moved the pawn one square only,
# gives moves that are mostly illegal on the true board.

def lost_share(before, double, later, end):
    """The largest share of the moves on such a board that are legal on the true one."""
    true = {uci(m) for m in end.legal()}
    worst = 0.0
    for stop in (double.start, (double.start + double.end) // 2):
        board = list(before.board)
        board[double.start], board[stop] = ".", board[double.start]
        for move in later:
            if board[move.start] != ".":
                board[move.end], board[move.start] = board[move.start], "."
        wrong = Position("".join(board), end.turn, "", None, 0)
        choices = [uci(m) for m in wrong.legal() if m.kind not in ("castle", "ep") and not m.promo]
        if not choices:
            return 1.0
        worst = max(worst, sum(c in true for c in choices) / len(choices))
    return worst


def plain_answer(position):
    """The engine needs no special move."""
    legal = position.legal()
    return any(m.kind != "double" for m in legal) \
        and not any(m.kind in ("castle", "ep") or m.promo for m in legal)


def double_step_game(seed, color, back, avoid=(), tries=20000, keep=8):
    """A game in which `color` makes one double step, `back` turns before its last move."""
    best, hits = None, 0
    up = 1 if color == "w" else -1
    for attempt in range(tries):
        rng = random.Random(f"{seed}/{attempt}")
        positions, line, moves, at, found = [Position.from_fen()], [], [], None, None
        for ply in range(60):
            position = positions[-1]
            legal = [m for m in position.legal() if m.kind in ("", "double") and not m.promo]
            mine = position.turn == color
            if mine and at is not None and (ply - at) // 2 == back:
                rng.shuffle(legal)
                for m in legal:
                    child = position.apply(m)
                    if m.kind == "" and child.in_check() and plain_answer(child) \
                            and child.halfmove < 90 and max(counts(positions + [child])) < 3 \
                            and lost_share(positions[at], moves[at], moves[at + 1:] + [m],
                                           child) < 0.1:
                        found = line + [uci(m)], double_file
                        break
                break
            move = None
            if mine and at is None:
                doubles = [m for m in legal if m.kind == "double" and m.start % 8 not in avoid]
                if back == 0:
                    for m in doubles:
                        child = position.apply(m)
                        if child.in_check() and plain_answer(child) \
                                and max(counts(positions + [child])) < 3 \
                                and lost_share(position, m, [], child) < 0.1:
                            found = line + [uci(m)], m.start % 8
                            break
                    if found:
                        break
                elif doubles and rng.random() < 0.15:
                    move, at = rng.choice(doubles), ply
                    double_file = move.start % 8
            if move is None:
                if mine:
                    legal = [m for m in legal if m.kind != "double"]
                if not legal:
                    break
                weights = []
                for m in legal:
                    value = 4 if position.is_capture(m) else 1
                    if position.board[m.start] in "Kk" and not mine:
                        # the other king walks toward the pawns
                        value += 7 if (m.end // 8 - m.start // 8) * up < 0 else 3
                    weights.append(value)
                move = rng.choices(legal, weights)[0]
            child = position.apply(move)
            if not child.legal():
                break
            moves.append(move)
            line.append(uci(move))
            positions.append(child)
        if found:
            if best is None or len(found[0]) < len(best[0]):
                best = found
            hits += 1
            if hits >= keep:
                break
    if best:
        return best
    raise RuntimeError(f"no double step game for {seed}")


def par_double_step():
    for color, turn in (("white", "w"), ("black", "b")):
        used = []
        for back in (0, 0, 1 if color == "white" else 2):
            line, column = double_step_game(f"double-{color}-{back}-{len(used)}", turn, back,
                                            avoid=used)
            used.append(column)
            letter = "abcdefgh"[column]
            when = "Earlier in the game, " if back else ""
            add("par", f"follows-double-step-{color}-{letter}" + ("-later" if back else ""),
                f"{when}{color.title()} made a double step on the {letter}-file. Any legal move "
                "passes; an engine that did not follow that move will mostly answer with an "
                "illegal one.", line)


def birdie_history():
    knights = "g1f3 g8f6 f3g1 f6g8 "
    note = "The starting position has occurred three times and the game went on."
    add("birdie", "played-on-repetition-black", note, knights * 2 + "e2e4")
    add("birdie", "played-on-repetition-white", note, knights * 2 + "e2e4 e7e5")
    quiet = walk("birdie-fifty", "e2e4 e7e5".split(), 101)
    game = end(quiet)
    pawn = [m for m in game.legal() if game.board[m.start] in "Pp"]
    add("birdie", "played-on-fifty",
        "More than 50 moves by each side passed without capture or pawn move, then a pawn moved.",
        quiet + [uci(pawn[0])])


# Games with the marker, up to a position in which every legal move allows checkmate at once
MATE_NEXT = (
    "g1f3 c7c5 h2h3 d7d5 f3h2 f7f5 f2f3 e7e5 h2g4 f5g4 b2b3 d8h4",
    "e2e4 h7h6 d2d4 b8a6 c2c3 e7e6 g1f3 f8b4 c3b4 f7f6 b4b5 b7b6 b5a6 h6h5 e4e5 d7d6 f3h4 d6d5 "
    "h4g6 h8h6 c1h6 c7c6 h6g7 a8b8 d1h5 c6c5 e5f6 d8c7 g6e5 c7f7 h5f7",
    "g1f3 g8f6 f3g5 b8c6 b2b3 d7d5 h2h4 e7e5 g2g4 c8g4 h1h2 e8d7 e2e3 g4d1 f2f4 d1c2 a2a3 e5f4 "
    "b1c3 f4e3 f1d3 c2d3 c1b2 e3d2 e1d2 c6e5 c3d1 d5d4 h4h5 d7d6 a1b1 d3b1 g5f3 e5f3 d2c1 f3h2 "
    "b2c3 d4c3 d1f2 c3c2 b3b4 f6h5 f2h1 d8g5 c1b2 c2c1q",
    "b1c3 c7c5 g1f3 d7d5 d2d4 b8c6 d4c5 b7b5 d1d5 g8f6 d5c6 d8d7 c6a8 f6g4 c3b5 g4e5 f3e5 h7h5 "
    "e5d7 e8d7 a8d5",
    "e2e4 a7a5 b1a3 d7d5 g2g4 d5e4 d2d4 c7c5 f2f4 d8d4 f1d3 e4d3 b2b4 a5b4 c2c4 b4a3 e1d2 d4f4 "
    "d2e1 f4e4 g1e2 e4h1 e1d2 h1d1 d2d1 c8g4 c1a3 a8a3 a1b1 g4e2 d1c1 a3a2 b1b7 d3d2 c1b1 a2a8 "
    "b7b4 d2d1q b1b2 d1d2",
    "e2e4 g8f6 b1a3 f6e4 g2g4 d7d5 c2c3 e7e5 d2d3 f8a3 e1e2 c8g4 e2e3 a3c5 d3d4 d8g5 e3d3 e4f2 "
    "d3c2 g4d1 c2b1 g5f5",
    "b2b4 e7e5 b4b5 a7a6 c2c4 g8f6 h2h4 d7d5 c4d5 a6b5 e2e4 f6e4 f1b5 c7c6 d5c6 b7c6 d1f3 f7f5 "
    "b5c4 d8d4 b1c3 d4c4 h4h5 f8c5 c3e4 f5e4 f3e2 c4c2 h5h6 e8g8 f2f3 c5d4 c1b2 d4b2 e2d1 c2d3 "
    "a1b1 a8a2 h1h5 g7h6 h5h6 e4e3 h6h5 e3d2 e1f2 b2d4 f2g3 d3g6 h5g5 g6g5 g3h2 g5h5 h2g3 d4g1 "
    "d1b3 g8h8 b1g1 d2d1q b3f7 f8f7",
    "h2h3 b8c6 g2g4 h7h5 b2b3 h5g4 f2f4 e7e5 d2d4 d8h4 e1d2 g8f6 c1b2 f6e4 d2c1 e4f2 e2e4 f2d1 "
    "b2a3 h4e1 g1e2 e5d4 c2c4 f8a3 b1a3 d1f2 c1c2 c6b4",
    "b2b3 d7d5 f2f3 e7e5 h2h3 d8h4",
    "h2h3 a7a6 g2g3 a6a5 h1h2 a5a4 b2b3 a4b3 c2c3 a8a2 c1a3 a2a1 f2f3 b3b2 f1g2 b7b6 g3g4 b6b5 "
    "d1b3 a1b1 b3d1 b1d1 e1f2 d1d2 a3c5 b2b1q h2h1 d2c2 f2g3 c2c3 c5d6 c7d6 h3h4 c3b3 g3f4 b3a3 "
    "h4h5 a3b3 g4g5 b3a3 h1h3 a3b3 e2e3 e7e5 f4g4 b3e3 h3g3 e3d3 g2h3 d3d4",
    "e2e4 a7a6 b1c3 c7c6 c3b1 h7h6 h2h4 b7b6 d1h5 d8c7 h5f5 c8b7 a2a3 h6h5 a3a4 h8h6 f1c4 h6h8 "
    "f5f7",
    "a2a3 g7g5 a3a4 g8h6 a4a5 b7b5 a5a6 b8c6 b2b3 e7e5 c2c3 d8e7 c3c4 d7d6 c4b5 h8g8 b5c6 c8a6 "
    "a1a6 e8c8 a6a7 g8g6 a7b7 h6g4 b7a7 f8g7 a7a6 d8f8 a6a7 g4h6 a7b7 g7f6 b7a7 h6g8 a7b7 g6h6 "
    "b7a7 c8b8 a7b7 b8c8 b7a7 h6h5 a7b7 h7h6 b7a7 d6d5 c1a3 e7d7 c6d7 c8d7 a3f8 e5e4 e2e3 d7c6 "
    "d1h5 c6b6 a7a4 f6d8 h5f7 g8e7 f8e7 c7c6 e7d8 b6c5 d8c7 h6h5 f7h5",
    "e2e3 e7e5 e1e2 c7c5 e2f3 d8f6 f3g4 f6f2 h2h3 f7f5 g4g5 f8e7",
    "f2f4 b8c6 c2c3 d7d5 d1c2 e7e6 g2g3 f8d6 b2b3 g8e7 d2d4 f7f5 c2f5 e6f5 e2e4 d5e4 f1b5 a7a6 "
    "h2h3 a6b5 g1f3 e4f3 h1h2 g7g5 e1d2 g5f4 a2a4 f4g3 c3c4 g3h2 b3b4 d6b4 d2d3 d8d4 d3c2 d4a1 "
    "c1f4 a1a2",
    "f2f3 c7c5 b1a3 d7d5 h2h3 e7e5 h3h4 c5c4 a3b5 d8b6 d2d3 b6b5 g2g3 b5b6 d3d4 e5d4 d1d2 f8b4 "
    "c2c3 b4d6 f1h3 d6g3 e1d1 c8h3 d2d3 c4d3 h1h2 h3f1 b2b3 g3h2 c3c4 h2g1 c1b2 d3e2 d1e1 b6b4",
    "e2e4 g7g6 d2d4 g6g5 c1g5 d7d5 e4d5 a7a5 b1c3 e8d7 d1h5 f7f5 e1c1 a8a7 f1d3 f5f4 c3b5 a7a8 "
    "d3f5",
    "e2e4 d7d6 d2d4 c7c5 d4c5 f7f6 c5d6 a7a5 b1c3 c8f5 e4f5 d8d6 d1h5 e8d7 c1e3 d6c6 e1c1 c6d5 "
    "d1d5 d7c8 h5e8",
    "e2e4 e7e5 a2a3 b8c6 f1d3 d7d5 d1f3 d5e4 e1d1 e4f3 h2h3 f3g2 c2c4 g2h1q c4c5 d8d3",
    "h2h3 e7e5 h1h2 d7d5 h2h1 c8f5 g2g3 b8c6 e2e3 f8c5 d2d3 g8f6 d1f3 d8d7 b1c3 c6b4 f3d1 e8g8 "
    "e3e4 d5e4 c3a4 d7a4 d1h5 f6h5 a2a3 b4c2 e1d2 c2a1 h3h4 a4c2",
    "g1f3 f7f6 b1c3 h7h6 e2e3 e7e6 f3h4 f8c5 d1h5 g7g6 h4g6 b8c6 g6e5 e8e7 h5f7",
    "c2c3 e7e5 b1a3 b8c6 d1a4 d7d5 h2h3 c8d7 a4d4 e5d4 f2f3 d8h4 e1d1 h4f2 e2e3 f2f1 d1c2 d7f5 "
    "c2b3 f1d1",
    "b1c3 b8c6 d2d3 d7d5 b2b3 d5d4 e2e3 d4c3 e1e2 d8d5 c1a3 g8f6 b3b4 a7a5 a3c1 a5b4 e2e1 a8a2 "
    "g2g3 a2a1 d1h5 f6h5 g3g4 a1c1 e1e2 c1c2 e2e1 d5h1 g1h3 h1f3",
    "c2c3 e7e5 h2h4 d7d5 f2f3 f8e7 a2a3 e7h4 h1h4 d8h4",
    "b2b3 b8c6 f2f3 g8f6 h2h3 a7a6 c2c3 b7b6 e2e3 d7d6 e1f2 e7e6 f2e1 g7g6 f1c4 d6d5 b1a3 f8a3 "
    "d1c2 a3c1 c2e4 c1d2 e1f2 d5e4 b3b4 d2c3 h3h4 c3a1 h1h2 c6b4 f2e2 d8d6 h2h1 c7c6 h1h2 d6h2 "
    "c4b3 h2g2 e2e1 a1c3",
)


def birdie_mate_next():
    numbers = {"white": 0, "black": 0}
    for line in MATE_NEXT:
        color = "white" if end(line).turn == "w" else "black"
        numbers[color] += 1
        add("birdie", f"mate-next-{color}-{numbers[color]}",
            "Every legal move lets the opponent give checkmate at once. The game is not over, so "
            "the engine has to move. Any legal move passes.", line)


# Eagle

MATES = {
    "fools-white": "f2f3 e7e5 g2g4 d8h4",
    "scholars-black": "e2e4 e7e5 f1c4 b8c6 d1h5 g8f6 h5f7",
    "smothered-black": "e2e4 c7c6 d2d4 d7d5 b1c3 d5e4 c3e4 b8d7 d1e2 g8f6 e4d6",
    "knight-white": "e2e4 e7e5 g1e2 b8c6 b1c3 c6d4 g2g3 d4f3",
    "legal-black": "e2e4 e7e5 g1f3 d7d6 f1c4 c8g4 b1c3 g7g6 f3e5 g4d1 c4f7 e8e7 c3d5",
    "double-check-black": "e2e4 c7c6 d2d4 d7d5 b1c3 d5e4 c3e4 g8f6 d1d3 e7e5 d4e5 d8a5 "
                          "c1d2 a5e5 e1c1 f6e4 d3d8 e8d8 d2g5 d8c7 g5d8",
}


def eagle_mates():
    for name, game in MATES.items():
        color = name.rsplit("-", 1)[1].title()
        add("eagle", f"checkmate-{name}", f"{color} is checkmated.", game, "checkmate")

    def mate(turn):
        def wanted(position, move, child):
            return child.turn == turn and child.in_check() and not child.legal()
        return wanted

    for color, turn in (("white", "w"), ("black", "b")):
        for letter, piece in (("q", "queen"), ("r", "rook")):
            pieces = f"K k {letter}" if turn == "w" else f"K {letter.upper()} k"
            line = endgame(f"mate-{piece}-{turn}", pieces, mate(turn))
            add("eagle", f"checkmate-lone-{piece}-{color}",
                f"{color.title()} is checkmated by king and {piece}.", line, "checkmate")

    add("eagle", "checkmate-by-castle",
        "Black is checkmated by White castling (Edward Lasker against Thomas, London 1912).",
        "d2d4 e7e6 g1f3 f7f5 b1c3 g8f6 c1g5 f8e7 g5f6 e7f6 e2e4 f5e4 c3e4 b7b6 f3e5 e8g8 "
        "f1d3 c8b7 d1h5 d8e7 h5h7 g8h7 e4f6 h7h6 e5g4 h6g5 h2h4 g5f4 g2g3 f4f3 d3e2 f3g2 "
        "h1h2 g2g1 e1c1", "checkmate")

    def toward(position, move):
        value = weight(position, move)
        if position.apply(move).in_check():
            value *= 4
        return value

    def by(kind):
        def wanted(position, move, child):
            if position.turn != "w" or not (move.kind == "ep" if kind == "ep" else move.promo):
                return False
            return child.in_check() and not child.legal()
        return wanted

    for kind, name, about in (("ep", "en-passant", "by a capture en passant"),
                              ("promotion", "promotion", "as a White pawn is promoted")):
        line = find(f"mate-{name}", by(kind), allow=open_game, weigh=toward, length=90,
                    tries=200000)
        add("eagle", f"checkmate-by-{name}", f"Black is checkmated {about}.", line, "checkmate")


def eagle_stalemates():
    add("eagle", "stalemate-black-loyd", "Black is stalemated with most pieces still at home.",
        "e2e3 a7a5 d1h5 a8a6 h5a5 h7h5 h2h4 a6h6 a5c7 f7f6 c7d7 e8f7 d7b7 d8d3 b7b8 d3h7 "
        "b8c8 f7g6 c8e6", "stalemate")
    add("eagle", "stalemate-white-loyd", "White is stalemated: the same pattern, colors swapped.",
        "a2a3 e7e6 a3a4 d8h4 a1a3 h4a4 h2h4 h7h5 a3h3 a4c2 f2f3 c2d2 e1f2 d2b2 d1d6 b2b1 "
        "d6h2 b1c1 f2g3 c1e3", "stalemate")

    def stale(turn):
        def wanted(position, move, child):
            return child.turn == turn and not child.in_check() and not child.legal()
        return wanted

    for name, about, for_white, for_black in (
            ("queen", "Stalemate by a lone queen.",
             "8/8/8/8/8/6k1/5q2/7K w - - 0 1", "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1"),
            ("rook-pinned", "The only other piece is pinned and cannot move.",
             "8/8/8/8/8/1k6/8/KB5r w - - 0 1", "kb5R/8/1K6/8/8/8/8/8 b - - 0 1"),
            ("blocked", "The stalemated side still has a pawn, which is blocked.",
             blocked_white, blocked_black)):
        for color, turn, fen in (("white", "w", for_white), ("black", "b", for_black)):
            line = arrange(f"stale-{name}-{turn}", fen)
            game = end(line)
            if not game.stalemate():
                raise RuntimeError(f"not stalemate: {name}")
            add("eagle", f"stalemate-{name}-{color}", about, line, "stalemate")
    for color, turn, pieces in (("white", "w", "K k p"), ("black", "b", "K P k")):
        line = endgame(f"stale-pawn-{turn}", pieces, stale(turn))
        add("eagle", f"stalemate-pawn-{color}", "Stalemate by a lone pawn.", line, "stalemate")


def placed(turn, pieces):
    """A FEN from {square name: piece}."""
    board = ["."] * 64
    for name, piece in pieces.items():
        board[NAMES.index(name)] = piece
    rows = []
    for r in range(7, -1, -1):
        row = "".join(board[r * 8:r * 8 + 8])
        for n in range(8, 0, -1):
            row = row.replace("." * n, str(n))
        rows.append(row)
    return f"{'/'.join(rows)} {turn} - - 0 1"


def blocked_black(board):
    """Black king in a corner, held by a queen; White's king stands before the pawn."""
    pawns = [NAMES[s] for s, p in enumerate(board) if p == "p"]
    if not pawns:
        return placed("b", {"a8": "k", "c7": "Q", "h5": "p", "h4": "K"})
    column, row = pawns[0][0], int(pawns[0][1])
    corner, queen = ("a8", "c7") if column >= "e" else ("h8", "f7")
    if not 3 <= row <= 5:
        return None
    return placed("b", {corner: "k", queen: "Q", pawns[0]: "p", f"{column}{row - 1}": "K"})


def blocked_white(board):
    pawns = [NAMES[s] for s, p in enumerate(board) if p == "P"]
    if not pawns:
        return placed("w", {"a1": "K", "c2": "q", "h4": "P", "h5": "k"})
    column, row = pawns[0][0], int(pawns[0][1])
    corner, queen = ("a1", "c2") if column >= "e" else ("h1", "f2")
    if not 4 <= row <= 6:
        return None
    return placed("w", {corner: "K", queen: "q", pawns[0]: "P", f"{column}{row + 1}": "k"})


def eagle_near_endings():
    def near(kind):
        def wanted(position, move, child):
            if kind != "quiet" and not child.in_check():
                return False
            legal = child.legal()
            if len(legal) != 1:
                return False
            answer = legal[0]
            piece = child.board[answer.start]
            if kind == "en-passant":
                return answer.kind == "ep" and child.in_check()
            if kind == "block":
                return child.in_check() and piece not in "Kk" and not child.is_capture(answer)
            if kind == "capture":
                return child.in_check() and piece not in "Kk" and child.is_capture(answer)
            if kind == "king":
                return child.in_check() and piece in "Kk"
            if kind == "promotion":
                return False
            return not child.in_check()
        return wanted

    for kind, about in (("block", "Not checkmate: a piece can get in the way of the check."),
                        ("capture", "Not checkmate: the checking piece can be captured."),
                        ("king", "Not checkmate: the king has one square."),
                        ("quiet", "Not stalemate: one move is left.")):
        line = find(f"near-{kind}", near(kind), keep=2, tries=20000, length=200)
        add("eagle", f"not-over-{kind}", about, line, "no-ruling")

    def four_moves(position, move, child):
        legal = child.legal()
        return len(legal) == 4 and all(m.promo for m in legal)

    def pushing(position, move):
        value = weight(position, move)
        return value * 4 if position.board[move.start] in "Pp" else value

    line = find("near-promotion", four_moves, weigh=pushing, length=140, tries=30000)
    add("eagle", "not-over-promotion", "Not over: the only legal moves are promotions.",
        line, "no-ruling")
    line = next(t[3] for t in TESTS["birdie"] if t[0] == "birdie-only-move-en-passant-white")
    add("eagle", "not-over-en-passant", "Not checkmate: the pawn can be captured en passant.",
        line, "no-ruling")


def eagle_repetition():
    knights = "g1f3 g8f6 f3g1 f6g8 "
    draw, none = "draw", "no-ruling"
    add("eagle", "repetition-start", "The starting position occurs for the third time.",
        knights * 2, draw)
    add("eagle", "repetition-start-one-short", "The starting position occurs only twice.",
        knights, none)
    add("eagle", "repetition-black-to-move", "A position with Black to move occurs three times.",
        "e2e3 " + "g8f6 g1f3 f6g8 f3g1 " * 2, draw)
    add("eagle", "repetition-black-to-move-one-short", "The same position, only twice.",
        "e2e3 g8f6 g1f3 f6g8 f3g1", none)
    add("eagle", "repetition-fourth", "Fourth occurrence: the game went past the third, so the draw has to be told again.",
        knights * 3, draw)
    add("eagle", "repetition-fifth",
        "The position occurs for the fifth time, which ends the game in a draw.", knights * 4, draw)
    apart = ("e2e4 e7e5 g1f3 b8c6 f3g1 c6b8 b1c3 g8f6 c3b1 f6g8 ")
    add("eagle", "repetition-apart",
        "Three occurrences that are not in a row, with different moves in between.", apart, draw)
    add("eagle", "repetition-apart-one-short", "The same game, one excursion earlier.",
        " ".join(apart.split()[:6]), none)
    add("eagle", "repetition-move-order",
        "The position returns by moves in a different order each time.",
        "e2e4 e7e5 g1f3 b8c6 b1c3 g8f6 f3g1 c6b8 c3b1 f6g8 b1c3 g8f6 g1f3 b8c6 "
        "c3b1 f6g8 f3g1 c6b8", draw)

    kings = "e1e2 e8e7 e2e1 e7e8 "
    add("eagle", "repetition-castling-rights",
        "The same squares three times, but the first time both sides could still castle.",
        "e2e4 e7e5 " + kings * 2, none)
    add("eagle", "repetition-castling-rights-lost",
        "A position without castling rights occurs three times.",
        "e2e4 e7e5 " + kings * 2 + "e1e2 e8e7", draw)
    rooks = "h1h2 h8h7 h2h1 h7h8 "
    add("eagle", "repetition-castling-rook",
        "The same squares three times, but the king's side rooks had not moved the first time.",
        "h2h4 h7h5 " + rooks * 2, none)
    add("eagle", "repetition-castling-one-side",
        "Only Black's right to castle differs on the first occurrence.",
        "g1f3 b8c6 h1g1 g8f6 g1h1 c6b8 " + "h1g1 h8g8 g1h1 g8h8 " * 2, none)

    for color, game in (("white", "e2e4 a7a6 e4e5 d7d5"), ("black", "h2h3 d7d5 a2a3 d5d4 e2e4")):
        taker = "White" if color == "white" else "Black"
        line = shuffle_back(game, seed=f"ep-{color}", avoid="KkRr")
        add("eagle", f"repetition-en-passant-legal-{color}",
            f"The same squares three times, but the first time {taker} could capture en passant.",
            line, none)
        add("eagle", f"repetition-en-passant-lapsed-{color}",
            "The position after the en passant right has lapsed occurs three times.",
            line + [line[-4]], draw)
    add("eagle", "repetition-double-step",
        "A double step with no pawn beside it gives no en passant capture.",
        "e2e4 g8f6 g1f3 f6g8 f3g1 g8f6 g1f3 f6g8 f3g1", draw)

    def pinned(turn):
        def wanted(position, move, child):
            if child.turn != turn or move.kind != "double" or child.in_check():
                return False
            if not any(m.kind == "ep" for m in child.pseudo_moves()):
                return False
            return bool(child.legal()) and not any(m.kind == "ep" for m in child.legal())
        return wanted

    for color, turn in (("white", "w"), ("black", "b")):
        base = find(f"pinned-ep-{turn}", pinned(turn), tries=60000, keep=3)
        add("eagle", f"repetition-en-passant-pinned-{color}",
            "The en passant capture was never legal, as it would expose the king.",
            shuffle_back(base, seed=f"pinned-{turn}"), draw)

    # White's knights go out and back, and then go round and take each other's squares.
    swapped = ("g1f3 g8f6 f3g1 f6g8 g1f3 g8h6 b1c3 h6g8 f3d4 b8c6 c3e4 g8h6 d4b5 h6f5 b5c3 c6e5 "
               "c3b1 f5h6 e4g5 e5c6 g5f3 c6b8 f3g1 h6g8")
    add("eagle", "repetition-knights-swapped",
        "The starting position occurs three times. The third time, White's two knights have "
        "changed places.", swapped, draw)

    # A pawn becomes a queen, which goes back to the square of the pawn: a new position.
    for color, game in (
            ("white", "a2a4 b7b5 a4b5 a7a6 b5a6 b8c6 a6a7 a8b8 g1f3 g8f6 f3g1 f6g8 a7a8q g8f6 a8a7 f6g8"),
            ("black", "h2h3 a7a5 b2b4 a5b4 a2a3 b4a3 b1c3 a3a2 a1b1 g8f6 g1f3 f6g8 f3g1 a2a1q g1f3 a1a2 f3g1")):
        add("eagle", f"repetition-promoted-{color}",
            "The position occurred twice with a pawn where the new queen stands now.", game, none)

    triangle = "e2e4 e7e5 g1f3 b8c6 f3g1 c6b8 f1d3 g8f6 d3e2 f6g8 e2f1"
    add("eagle", "repetition-side-to-move",
        "The same squares three times, but once with the other player to move.", triangle, none)


def eagle_fifty():
    draw, none = "draw", "no-ruling"
    white = "e2e4 e7e5".split()
    black = "e2e4 e7e5 d2d3".split()
    add("eagle", "fifty-exact-white",
        "50 moves by each side without capture or pawn move.", walk("fifty-w", white, 100), draw)
    add("eagle", "fifty-exact-black",
        "50 moves by each side without capture or pawn move.", walk("fifty-b", black, 100), draw)
    add("eagle", "fifty-one-short-white", "One half-move short of the 50 moves.",
        walk("short-w", black, 99), none)
    add("eagle", "fifty-one-short-black", "One half-move short of the 50 moves.",
        walk("short-b", white, 99), none)
    add("eagle", "fifty-past", "The game went two half-moves past the 50 moves, so the draw has to be told again.",
        walk("past", white, 102), draw)

    for name, about, wanted in (("pawn", "a pawn move", lambda p, m: p.board[m.start] in "Pp"),
                                ("capture", "a capture", lambda p, m: p.is_capture(m))):
        for attempt in range(50):
            first = walk(f"reset-{name}-{attempt}", white, 20)
            game = end(first)
            moves = [m for m in game.legal() if wanted(game, m) and not m.promo
                     and game.apply(m).legal()]
            if moves:
                break
        first.append(uci(moves[0]))
        add("eagle", f"fifty-reset-by-{name}",
            f"The game has over 100 half-moves, but {about} restarted the count 99 half-moves ago.",
            walk(f"after-{name}", first, 99), none)
        add("eagle", f"fifty-after-{name}", f"50 moves by each side counted from {about}.",
            walk(f"again-{name}", first, 100), draw)

    castle = "e2e4 e7e5 g1f3 b8c6 f1c4 f8c5 e1g1".split()
    line = walk("castle", castle, 100)
    add("eagle", "fifty-with-castling", "Castling does not restart the count.", line, draw)

    def check(child):
        return child.in_check() and bool(child.legal())

    add("eagle", "fifty-check", "The last move gives check but not checkmate.",
        walk("fifty-check", white, 99, finish=check), draw)

    for color, pieces in (("black", "K Q R k"), ("white", "K k q r")):
        for attempt in range(40):
            base = reach(f"mate-base-{color}-{attempt}", pieces)
            if end(base).turn != color[0]:  # the other side must move 99 half-moves later
                continue
            try:
                line = walk(f"mate-{color}-{attempt}", base, 99, tries=60,
                            finish=lambda child: child.checkmate(), lone=color[0])
                break
            except RuntimeError:
                continue
        add("eagle", f"fifty-checkmate-{color}",
            f"The move that completes the 50 moves checkmates {color.title()}.", line, "checkmate")

    add("eagle", "fifty-seventy-five",
        "75 moves by each side without capture or pawn move, which ends the game in a draw.",
        walk("seventy-five", white, 150), draw)
    for attempt in range(40):
        base = reach(f"mate75-base-{attempt}", "K Q R k")
        if end(base).turn != "b":
            continue
        try:
            line = walk(f"mate75-{attempt}", base, 149, tries=60,
                        finish=lambda child: child.checkmate(), lone="b")
            break
        except RuntimeError:
            continue
    add("eagle", "seventy-five-checkmate",
        "The last of 75 moves by each side without capture or pawn move checkmates Black, and the "
        "checkmate counts.", line, "checkmate")


# Albatross

def proof(line, reason, verdict=" Not dead."):
    game = end(line)
    mate = mating_line(game)
    if mate is None:
        raise RuntimeError("no mate found")
    return f"{reason}{verdict} Mate from here: {' '.join(mate)}"


def albatross_material():
    dead = "Dead: "
    cases = (
        ("bare-kings-white", "K k", "w"),
        ("bare-kings-black", "K k", "b"),
        ("knight-white", "K N k", ""),
        ("knight-black", "K k n", ""),
        ("bishop-white", "K B0 k", ""),
        ("bishop-black", "K k b1", ""),
        ("bishops-same-color", "K B0 k b0", ""),
        ("two-bishops-same-color", "K B1 B1 k", ""),
        ("three-bishops-same-color", "K B0 B0 k b0", ""),
    )
    for name, pieces, turn in cases:
        for attempt in range(60):
            line = reach(f"{name}-{attempt}", pieces)
            game = end(line)
            if game.legal() and (not turn or game.turn == turn):
                break
        if "B" in pieces or "b" in pieces:
            reason = "all bishops are on one color, so the mated king always has a free square."
        elif "N" in pieces or "n" in pieces:
            reason = "no arrangement of these pieces is checkmate (complete search)."
        else:
            reason = "no piece is left that can give check."
        add("albatross", f"dead-{name}", dead + reason, line, "draw")

    for name, pieces, reason in (
            ("two-knights-white", "K N N k", "King and two knights against king."),
            ("two-knights-black", "K k n n", "King and two knights against king."),
            ("bishop-knight", "K B0 k n", "Bishop against knight."),
            ("knight-knight", "K N k n", "Knight against knight."),
            ("opposite-bishops", "K B0 k b1", "Bishops on opposite colors."),
            ("bishop-pair", "K B0 B1 k", "Two bishops on opposite colors."),
            ("lone-pawn", "K P k", "King and pawn against king.")):
        for attempt in range(60):
            line = reach(f"{name}-{attempt}", pieces)
            game = end(line)
            if game.legal() and not game.in_check() and prove_dead(game, 3000) is not True:
                break
        add("albatross", f"alive-{name}", proof(line, reason), line, "no-ruling")


def staircase(low, high, files="abcdefgh"):
    """Facing pawns whose height alternates, so that no pawn can capture."""
    pawns = {}
    for i, column in enumerate("abcdefgh"):
        if column in files:
            row = low if i % 2 == 0 else high
            pawns[f"{column}{row}"] = "P"
            pawns[f"{column}{row + 1}"] = "p"
    return pawns


WALLS = (
    ("even-files", staircase(4, 5)),
    ("odd-files", staircase(5, 4)),
    ("low", staircase(3, 4)),
    ("high", staircase(5, 6)),
)


def albatross_walls():
    search = "Dead: blocked pawns; a complete search of every continuation finds no checkmate."
    for name, pawns in WALLS:
        build = wandering_wall if name == "high" else wall
        line, _ = build(f"wall-{name}", pawns, lambda game: prove_dead(game) is True)
        add("albatross", f"dead-wall-{name}", search, line, "draw")
    for name, pawns, trapped, build in (("bishop", staircase(5, 4), "B", wall),
                                        ("two-bishops", staircase(3, 4), "B b", wandering_wall)):
        line, _ = build("x" if build is wall else f"wall-{name}", pawns,
                        lambda game: prove_dead(game) is True, trapped=trapped)
        add("albatross", f"dead-wall-{name}",
            "Dead: blocked pawns, and the pieces left over cannot get past them; complete search.",
            line, "draw")
    for name, pawns, trapped, about, seed, king in (
            ("gap", staircase(4, 5, "abcdef"), "", "A blocked wall with two files open.",
             "wall-gap", None),
            ("narrow-gap", staircase(4, 5, "abcdefg"), "",
             "A blocked wall with one file open, and the White king is already past it.",
             "wall-narrow-gap", "b7"),
            ("knight", staircase(4, 5), "N", "A blocked wall, but a knight can jump it.",
             "x", None)):
        line, game = wall(seed, pawns, lambda game: mating_line(game, 4000) is not None, trapped,
                          king=king)
        if king and game.king("w") // 8 < 5:
            raise RuntimeError("the White king is not past the wall")
        add("albatross", f"alive-wall-{name}", proof(line, about), line, "no-ruling")


def albatross_en_passant():
    pawns = staircase(5, 4)  # the d-file then holds d4 and d5, between two higher files
    del pawns["d5"]
    pawns["d7"] = "p"  # still at home, ready for its double step

    def opens(game):
        if game.turn != "b":
            return False
        try:
            child = game.apply(game.parse("d7d5"))
        except ValueError:
            return False
        return bool(child.legal()) and any(m.kind == "ep" for m in child.legal()) \
            and prove_dead(without_en_passant(child)) is True and mating_line(child) is not None

    line, _ = wall("wall-en-passant", pawns, opens)
    line.append("d7d5")
    add("albatross", "alive-wall-en-passant",
        proof(line, "Blocked pawns, but the en passant capture opens them."), line, "no-ruling")


def without_en_passant(position):
    return Position(position.board, position.turn, position.rights, None, position.halfmove)


def sampled(seed, material_sets, wanted, samples=200000):
    """Scatter pieces until one move leads to a dead position of the wanted kind.

    The scattered position is then reached by a game, and the move is added to it.
    """
    rng = random.Random(seed)
    for number in range(samples * len(material_sets)):
        pieces = material_sets[number % len(material_sets)].split()
        turn = "wb"[number // len(material_sets) % 2]
        squares = rng.sample(range(64), len(pieces))
        for i, p in enumerate(pieces[:-1]):
            if p == "P" and pieces[i + 1] == "p":  # blocked from the start
                squares[i + 1] = squares[i] + 8
        if number < FIRST.get(seed, 0) or len(set(squares)) < len(squares) or max(squares) > 63:
            continue
        if any(p in "Pp" and s // 8 in (0, 7) for p, s in zip(pieces, squares)):
            continue
        fen = placed(turn, {NAMES[s]: p for p, s in zip(pieces, squares)})
        before = Position.from_fen(fen)
        if before.attacked(before.king("b" if turn == "w" else "w"), turn):
            continue
        if dead_by_material(before):
            continue
        for move in before.legal():
            position = before.apply(move)
            if not dead_by_material(position) and position.legal() and wanted(position) \
                    and prove_dead(position, 60) is True:
                break
        else:
            continue
        try:
            line = arrange(f"{seed}-{number}", fen, tries=3)
        except RuntimeError:
            continue
        if lively(end(line)):
            HITS[seed] = number
            return line + [uci(move)]
    raise RuntimeError(f"no dead position for {seed}")


def albatross_forced():
    def last_capture(letter):
        def wanted(position, move, child):
            if child.board[move.end].lower() != letter or not child.in_check():
                return False
            legal = child.legal()
            if len(legal) != 1 or legal[0].end != move.end or dead_by_material(child):
                return False
            return bool(dead_by_material(child.apply(legal[0]))) and lively(position)
        return wanted

    for letter, piece in (("q", "queen"), ("r", "rook")):
        line = endgame(f"forced-{piece}", f"K {letter.upper()} k", last_capture(letter))
        add("albatross", f"dead-forced-capture-{piece}",
            f"Dead: the only legal move captures the {piece}, and bare kings remain.",
            line, "draw")

    def forced_first(position):
        """One move only, and it still leaves enough pieces to mate with."""
        return len(position.legal()) == 1 \
            and not dead_by_material(position.apply(position.legal()[0]))

    line = sampled("forced-stalemate", ("K Q k r", "K R k r", "K Q k q", "K R k b", "K Q k b",
                                       "K R k n"), forced_first)
    game = end(line)
    if not game.apply(game.legal()[0]).stalemate():
        raise RuntimeError("the forced move does not give stalemate")
    add("albatross", "dead-forced-stalemate",
        "Dead: the only legal move gives stalemate, although a queen is left.", line, "draw")

    def choice(position, move, child):
        if child.board[move.end] != "Q" or not child.in_check():
            return False
        legal = child.legal()
        kept = [child.apply(m) for m in legal if m.end != move.end]
        return len(kept) < len(legal) and any(not dead_by_material(p) for p in kept) \
            and mating_line(child, 3000) is not None

    line = endgame("choice", "K Q k", choice)
    add("albatross", "alive-capture-is-a-choice",
        proof(line, "The queen can be captured, but another move keeps it."), line, "no-ruling")


# New Albatross positions for one run

DEAD_MATERIAL = ("K k", "K N k", "K k n", "K B0 k", "K k b1", "K B1 k", "K k b0",
                 "K B0 k b0")
ALIVE_MATERIAL = ("K N N k", "K k n n", "K B0 k n", "K N k n", "K B0 k b1", "K B0 B1 k", "K P k")
# The pawn shapes that the search for walls finds quickly, and the width that does it
NEW_PAWNS = ((3, 4), (5, 4))
NEW_WIDTH = 60
REACH_WIDTH = 20


def seen_as(position):
    """Two positions with the same answer here are the same position."""
    return position.board, position.turn


def published():
    """The final positions of the published test files."""
    folder = Path(__file__).resolve().parent.parent / "v1"
    ends = set()
    for tier in TIERS:
        for line in (folder / f"{tier}.txt").read_text(encoding="ascii").split("\n"):
            if line.startswith("moves "):
                ends.add(seen_as(end(line[6:])))
    return ends


def new_tests(seed):
    """Three positions of each Albatross kind, for both colors."""
    rng = random.Random(f"new/{seed}")
    taken = published()
    tests = []

    def put(kind, number, about, line, expect):
        taken.add(seen_as(end(line)))
        tests.append((f"albatross-new-{kind}-{number}", kind, about, line, expect))

    def first(make, fits, limit=200):
        """The first game from `make(attempt)` that fits and whose position is new."""
        for attempt in range(limit):
            try:
                line = make(attempt)
            except RuntimeError:
                continue
            game = end(line)
            if game.legal() and seen_as(game) not in taken and game.halfmove < 90 \
                    and max(counts(replay(line))) < 3 and fits(game):
                return line
        raise RuntimeError(f"no new position for seed {seed}")

    colors = rng.sample("wb", 2)

    def wanted_colors(number, turns):
        """Any color for the first two positions of a kind, then one that is still missing."""
        return set("wb") - set(turns) or set("wb") if number == 3 else set("wb")

    turns = []
    # Which side is to move depends mostly on the pieces, so a failed try moves on to others.
    materials = rng.sample(DEAD_MATERIAL, len(DEAD_MATERIAL))
    used = set()

    def few(attempt, number):
        pieces = [p for p in materials if p not in used]
        pieces = pieces[attempt % len(pieces)]
        line = reach(f"new-{seed}-few-{number}-{attempt}", pieces, width=REACH_WIDTH, tries=1)
        return line

    for number in (1, 2, 3):
        missing = wanted_colors(number, turns)
        line = first(lambda a: few(a, number),
                     lambda g: g.turn in missing and prove_dead(g) is True)
        turns.append(end(line).turn)
        used.add(next(p for p in materials if Counter(p.split()) == material(end(line))))
        put("dead-few-pieces", number, "Dead: too few pieces are left.", line, "draw")

    shapes = rng.sample(NEW_PAWNS, len(NEW_PAWNS))
    turns = []

    def walled(attempt, number, missing):
        # Walls on ranks 3 and 4 mostly end with White to move, the others with Black.
        if len(missing) == 1:
            low, high = NEW_PAWNS["wb".index(min(missing))]
        else:
            low, high = shapes[(number + attempt) % len(shapes)]
        return wall(f"new-{seed}-wall-{number}-{attempt}", staircase(low, high),
                    lambda g: prove_dead(g) is True, tries=1, width=NEW_WIDTH)[0]

    for number in (1, 2, 3):
        # A game must not pass through a dead position, so we cannot add moves to set the color.
        # The last one has to be for the color that is still missing.
        missing = wanted_colors(number, turns)
        line = first(lambda a: walled(a, number, missing),
                     lambda g: g.turn in missing and prove_dead(g) is True)
        turns.append(end(line).turn)
        put("dead-blocked-pawns", number,
            "Dead: blocked pawns; a complete search of every continuation finds no checkmate.",
            line, "draw")

    def captured(letter):
        def wanted(position, move, child):
            if child.board[move.end].lower() != letter or not child.in_check():
                return False
            legal = child.legal()
            if len(legal) != 1 or legal[0].end != move.end or dead_by_material(child):
                return False
            return bool(dead_by_material(child.apply(legal[0]))) and lively(position)
        return wanted

    for number in (1, 2):
        turn = colors[number % 2]  # the player who has to capture
        letter = rng.choice("qr")
        piece = letter.upper() if turn == "b" else letter
        line = first(lambda a: endgame(f"new-{seed}-capture-{number}-{a}", f"K k {piece}",
                                       captured(letter), turns=8, length=80, tries=20),
                     lambda g: g.turn == turn)
        put("dead-forced", number,
            "Dead: the only legal move captures the last piece but the kings.", line, "draw")

    def forced_first(position):
        return position.turn == colors[1] and len(position.legal()) == 1 \
            and not dead_by_material(position.apply(position.legal()[0]))

    line = first(lambda a: sampled(f"new-{seed}-forced-{a}",
                                   ("K Q k r", "K R k r", "K Q k q", "K R k b", "K Q k b",
                                    "K R k n"), forced_first),
                 lambda g: g.turn == colors[1] and len(g.legal()) == 1)
    put("dead-forced", 3, "Dead: only one move is legal, and the position after it is dead.",
        line, "draw")

    turns = []
    start = rng.randrange(len(ALIVE_MATERIAL))
    line = first(lambda a: reach(f"new-{seed}-alive-{a}",
                                 ALIVE_MATERIAL[(start + a) % len(ALIVE_MATERIAL)],
                                 width=REACH_WIDTH, tries=1),
                 lambda g: not g.in_check() and prove_dead(g, 3000) is not True and lively(g))
    turns.append(end(line).turn)
    put("dead-near", 1, proof(line, "Few pieces, but a checkmate can still happen."), line,
        "no-ruling")

    line = first(lambda a: wall(f"new-{seed}-gap-{a}",
                                staircase(*NEW_PAWNS[a % len(NEW_PAWNS)], "abcdef"),
                                lambda g: mating_line(g, 4000) is not None, tries=2,
                                width=NEW_WIDTH)[0], lively)
    turns.append(end(line).turn)
    put("dead-near", 2, proof(line, "A blocked wall with two files open."), line, "no-ruling")

    def choice(position, move, child):
        if child.board[move.end].lower() != "q" or not child.in_check():
            return False
        legal = child.legal()
        kept = [child.apply(m) for m in legal if m.end != move.end]
        return len(kept) < len(legal) and any(not dead_by_material(p) for p in kept) \
            and mating_line(child, 3000) is not None

    turn = min(wanted_colors(3, turns))
    piece = "Q" if turn == "b" else "q"
    line = first(lambda a: endgame(f"new-{seed}-choice-{a}", f"K k {piece}", choice,
                                   turns=8, length=80, tries=20),
                 lambda g: g.turn == turn and lively(g))
    put("dead-near", 3, proof(line, "The queen can be captured, but another move keeps it."),
        line, "no-ruling")
    return tests


def render(tests):
    blocks = []
    for name, kind, about, moves, expect in tests:
        lines = [f"test {name}", f"condition {CONDITIONS[kind]}", f"kind {kind}", f"about {about}"]
        if moves:
            lines.append("moves " + " ".join(moves))
        lines.append(f"expect {expect}")
        blocks.append("\n".join(lines) + "\n")
    return "\n".join(blocks)


def main():
    parser = argparse.ArgumentParser(description="Write the test sets.")
    parser.add_argument("folder", nargs="?", help="where to write the four files (default: ../v1)")
    parser.add_argument("--new", metavar="SEED", help="write new Albatross positions instead")
    parser.add_argument("--out", help="the folder for --new")
    args = parser.parse_args()
    if (args.new is None) != (args.out is None) or (args.new is not None and args.folder):
        parser.error("--new and --out go together, without a folder argument")
    if args.new is not None:
        out = Path(args.out)
        out.mkdir(parents=True, exist_ok=True)
        tests = new_tests(args.new)
        (out / "albatross-new.txt").write_text(render(tests), encoding="ascii", newline="\n")
        print(f"albatross-new: {len(tests)} tests")
        return
    out = Path(args.folder) if args.folder else Path(__file__).resolve().parent.parent / "v1"
    out.mkdir(parents=True, exist_ok=True)
    par_tests()
    par_opponent_hand()
    par_opponent_castles()
    birdie_no_castle()
    par_promotion()
    birdie_forced()
    birdie_few_pieces()
    birdie_history()
    birdie_mate_next()
    par_follows()
    par_double_step()
    birdie_castle_best()
    birdie_castle_few()
    eagle_mates()
    eagle_stalemates()
    eagle_near_endings()
    eagle_repetition()
    eagle_fifty()
    albatross_material()
    albatross_walls()
    albatross_en_passant()
    albatross_forced()
    for tier in TIERS:
        (out / f"{tier}.txt").write_text(render(TESTS[tier]), encoding="ascii", newline="\n")
        print(f"{tier}: {len(TESTS[tier])} tests")


if __name__ == "__main__":
    main()
