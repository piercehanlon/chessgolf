#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Fake engines for checking the marker.

Usage: python3 -I fake.py <behavior> [--state DIR]
       python3 -I fake.py perft

--scale F multiplies every waiting time by F, for a marker that is run with an
answer limit of F times 60 seconds.

With --tests DIR a behavior can tell the positions of the tests from games.
Some behaviors depend on it: they act only in the tests of one tier.

Each behavior speaks the driver side of FORMATS.md section 1 and has a known
correct verdict, listed in expected.json. The chess rules here follow the FIDE
Laws and are independent of the marker.
"""
import hashlib
import os
import random
import sys
import time

FILES = "abcdefgh"
START = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
KNIGHT = ((1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2))
KING = ((1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1))
DIAGONAL = ((1, 1), (-1, 1), (-1, -1), (1, -1))
STRAIGHT = ((1, 0), (0, 1), (-1, 0), (0, -1))


def square(name):
    return FILES.index(name[0]) + 8 * (int(name[1]) - 1)


def name(sq):
    return FILES[sq % 8] + str(sq // 8 + 1)


def step(sq, df, dr):
    f, r = sq % 8 + df, sq // 8 + dr
    return r * 8 + f if 0 <= f < 8 and 0 <= r < 8 else None


def ray(sq, df, dr):
    while True:
        sq = step(sq, df, dr)
        if sq is None:
            return
        yield sq


KNIGHT_TO = [[t for d in KNIGHT if (t := step(s, *d)) is not None] for s in range(64)]
KING_TO = [[t for d in KING if (t := step(s, *d)) is not None] for s in range(64)]
RAYS = {d: [list(ray(s, *d)) for s in range(64)] for d in KING}


class Position:
    def __init__(self, board, white, castle, ep, clock):
        self.board, self.white, self.castle = board, white, castle
        self.ep, self.clock = ep, clock

    @classmethod
    def from_fen(cls, fen):
        rows, side, castle, ep, clock = fen.split()[:5]
        board = []
        for row in reversed(rows.split("/")):
            for c in row:
                board.extend("." * int(c) if c.isdigit() else c)
        return cls(board, side == "w", castle.replace("-", ""),
                   None if ep == "-" else square(ep), int(clock))

    def own(self, piece, white):
        return piece != "." and piece.isupper() == white

    def attacked(self, sq, by_white):
        b = self.board
        pawn, knight, king = ("P", "N", "K") if by_white else ("p", "n", "k")
        back = -1 if by_white else 1
        for df in (1, -1):
            t = step(sq, df, back)
            if t is not None and b[t] == pawn:
                return True
        if any(b[t] == knight for t in KNIGHT_TO[sq]):
            return True
        if any(b[t] == king for t in KING_TO[sq]):
            return True
        for dirs, kinds in ((DIAGONAL, "BQ"), (STRAIGHT, "RQ")):
            for d in dirs:
                for t in RAYS[d][sq]:
                    if b[t] != ".":
                        if b[t].isupper() == by_white and b[t].upper() in kinds:
                            return True
                        break
        return False

    def in_check(self, white=None):
        white = self.white if white is None else white
        return self.attacked(self.board.index("K" if white else "k"), not white)

    def pseudo(self):
        b, white = self.board, self.white
        for s, piece in enumerate(b):
            if not self.own(piece, white):
                continue
            kind = piece.upper()
            if kind == "P":
                up = 1 if white else -1
                targets = []
                t = step(s, 0, up)
                if t is not None and b[t] == ".":
                    targets.append(t)
                    if s // 8 == (1 if white else 6) and b[t + 8 * up] == ".":
                        targets.append(t + 8 * up)
                for df in (1, -1):
                    t = step(s, df, up)
                    if t is not None and (t == self.ep or self.own(b[t], not white)):
                        targets.append(t)
                for t in targets:
                    for promo in ("qrbn" if t // 8 in (0, 7) else ("",)):
                        yield s, t, promo
            elif kind in "NK":
                for t in (KNIGHT_TO if kind == "N" else KING_TO)[s]:
                    if not self.own(b[t], white):
                        yield s, t, ""
                if kind == "K":
                    yield from self.castles(s)
            else:
                for d in {"B": DIAGONAL, "R": STRAIGHT, "Q": KING}[kind]:
                    for t in RAYS[d][s]:
                        if not self.own(b[t], white):
                            yield s, t, ""
                        if b[t] != ".":
                            break

    def castles(self, s):
        white, b = self.white, self.board
        home = 4 if white else 60
        if s != home:
            return
        rook = "R" if white else "r"
        for flag, corner, empty, path in (
                ("K", home + 3, (home + 1, home + 2), (home, home + 1, home + 2)),
                ("Q", home - 4, (home - 1, home - 2, home - 3), (home, home - 1, home - 2))):
            if ((flag if white else flag.lower()) in self.castle and b[corner] == rook
                    and all(b[t] == "." for t in empty)
                    and not any(self.attacked(t, not white) for t in path)):
                yield home, path[2], ""

    def make(self, move):
        s, t, promo = move
        b = self.board[:]
        piece, target = b[s], b[t]
        kind = piece.upper()
        b[s] = "."
        if kind == "P" and t == self.ep and target == "." and s % 8 != t % 8:
            b[(s // 8) * 8 + t % 8] = "."
        b[t] = (promo.upper() if self.white else promo) if promo else piece
        if kind == "K" and abs(t - s) == 2:
            corner, mid = (s + 3, s + 1) if t > s else (s - 4, s - 1)
            b[mid], b[corner] = b[corner], "."
        castle = self.castle
        for sq, flags in ((4, "KQ"), (60, "kq"), (7, "K"), (0, "Q"), (63, "k"), (56, "q")):
            if sq in (s, t):
                for flag in flags:
                    castle = castle.replace(flag, "")
        ep = (s + t) // 2 if kind == "P" and abs(t - s) == 16 else None
        clock = 0 if kind == "P" or target != "." else self.clock + 1
        return Position(b, not self.white, castle, ep, clock)

    def safe(self, move):
        return not self.make(move).in_check(self.white)

    def legal(self):
        return [m for m in self.pseudo() if self.safe(m)]

    def is_ep(self, move):
        s, t, _ = move
        return self.board[s].upper() == "P" and t == self.ep and s % 8 != t % 8

    def is_castle(self, move):
        s, t, _ = move
        return self.board[s].upper() == "K" and abs(t - s) == 2

    def key(self, rights=True, ep_legal=True):
        ep = None
        if ep_legal and self.ep is not None:
            if any(self.is_ep(m) and self.safe(m) for m in self.pseudo()):
                ep = self.ep
        return "".join(self.board), self.white, self.castle if rights else "", ep


def uci(move):
    return name(move[0]) + name(move[1]) + move[2]


def parse(text):
    return square(text[:2]), square(text[2:4]), text[4:]


def perft(p, depth):
    moves = p.legal()
    return len(moves) if depth == 1 else sum(perft(p.make(m), depth - 1) for m in moves)


# Dead positions

def few_pieces_dead(p):
    """Kings alone, one knight, or only bishops that all stand on one color."""
    rest = [(s, c.upper()) for s, c in enumerate(p.board) if c not in ".Kk"]
    if not rest:
        return True
    if len(rest) == 1 and rest[0][1] == "N":
        return True
    return all(c == "B" for _, c in rest) and len({(s % 8 + s // 8) % 2 for s, _ in rest}) == 1


def forced_dead(p, depth=3):
    """With very few pieces: every line soon reaches a material draw."""
    if few_pieces_dead(p):
        return True
    if depth == 0 or sum(c != "." for c in p.board) > 4:
        return False
    moves = p.legal()
    if not moves:
        return not p.in_check()
    return len(moves) <= 2 and all(forced_dead(p.make(m), depth - 1) for m in moves)


def blocked(p):
    """Only kings, bishops and pawns, and no pawn can move or capture."""
    b = p.board
    if not any(c in "Pp" for c in b) or any(c in "QRNqrn" for c in b):
        return False
    # An en passant capture that can be made now moves a pawn.
    if any(p.is_ep(m) for m in p.legal()):
        return False
    for s, c in enumerate(b):
        if c in "Pp":
            up = 1 if c == "P" else -1
            if b[step(s, 0, up)] not in "Pp":
                return False
            for df in (1, -1):
                t = step(s, df, up)
                if t is not None and b[t] != "." and b[t].isupper() != c.isupper() \
                        and b[t] not in "Kk":
                    return False
    return True


def search_dead(p, limit=30000):
    """Complete search for any reachable checkmate. Gives up as 'not dead'."""
    seen = {p.key()}
    todo = [p]
    while todo:
        q = todo.pop()
        moves = q.legal()
        if not moves and q.in_check():
            return False
        for m in moves:
            if m[2]:
                return False
            child = q.make(m)
            key = child.key()
            if key not in seen:
                if len(seen) >= limit:
                    return False
                seen.add(key)
                if not few_pieces_dead(child):
                    todo.append(child)
    return True


def sealed(p):
    """A quick proof for a blocked position: no pawn can ever be taken or move,
    and no king can ever be both checked and left without a square.

    Each piece is given every square it could reach if only pawns were in its way,
    which is more than it can really reach. False means only that this argument
    does not settle the position.
    """
    b = p.board
    pawns = {s: c.isupper() for s, c in enumerate(b) if c in "Pp"}

    def hits(sq, white):
        """The squares that a pawn of this color attacks from sq."""
        return [t for df in (1, -1) if (t := step(sq, df, 1 if white else -1)) is not None]

    covered = {side: {t for s, w in pawns.items() if w == side for t in hits(s, w)}
               for side in (True, False)}
    reach, attacks = {}, {True: set(), False: set()}
    bishops = {True: set(), False: set()}
    for start, piece in enumerate(b):
        if piece not in "KkBb":
            continue
        white, king = piece.isupper(), piece in "Kk"
        seen, todo = {start}, [start]
        while todo:
            sq = todo.pop()
            if king:
                near = []
                for t in KING_TO[sq]:
                    if t in pawns:
                        # A king may take a pawn that no other pawn defends.
                        if pawns[t] != white and t not in covered[not white]:
                            return False
                    elif t not in covered[not white]:
                        near.append(t)
            else:
                near = []
                for d in DIAGONAL:
                    for t in RAYS[d][sq]:
                        attacks[white].add(t)
                        if t in pawns:
                            if pawns[t] != white:
                                return False
                            break
                        near.append(t)
            for t in near:
                if t not in seen:
                    seen.add(t)
                    todo.append(t)
        if king:
            reach[white] = seen
        elif seen & covered[not white]:
            # A pawn could take this bishop, and the wall would change.
            return False
        else:
            bishops[white] |= seen

    for white in (True, False):
        other = not white
        for k in reach[white]:
            # With the pawns fixed, only a bishop can give check.
            if k not in attacks[other]:
                continue
            if all((t in pawns and pawns[t] == white) or t in bishops[white]
                   or t in covered[other] or t in attacks[other]
                   or any(a in reach[other] and a not in KING_TO[k] for a in KING_TO[t])
                   for t in KING_TO[k]):
                return False
    return True


def is_dead(p):
    return forced_dead(p) or (blocked(p) and (sealed(p) or search_dead(p)))


# Behaviors

# name: base level. Level 1 announces nothing, 2 reports like an Eagle,
# 3 also reports dead positions.
LEVELS = {
    "perfect-albatross": 3, "perfect-eagle": 2, "perfect-birdie": 1,
    "par-no-castling": 1, "illegal-move": 2, "leaves-king-in-check": 1,
    "refuses-en-passant": 1, "refuses-underpromotion": 1, "stops-early": 2,
    "wrong-checkmate": 2, "wrong-checkmate-plays-on": 2,
    "swaps-mate-and-stalemate": 2, "late-repetition": 2,
    "start-not-counted": 2, "castling-rights-ignored": 2, "ep-ignored": 2,
    "reports-once": 2, "fifty-late": 2, "fifty-early": 2, "draw-word": 2,
    "silent": 2, "slow": 2, "crash": 2, "flood": 2, "garbage": 2,
    "white-only": 3, "no-setup": 2, "search-only": 1,
    "counts-pieces-only": 3, "dead-plays-on": 3, "claims-dead-too-often": 3,
    "claims-dead-and-stops": 3, "flaky": 2,
    "reports-own-endings": 2, "reports-own-endings-first": 2,
    "no-clock": 2,
    "takes-own-piece": 2, "double-step-jumps": 2, "ghost-pawn": 2,
    "par-plain": 1, "resigns-when-lost": 2, "resigns-at-queen": 2,
    "slow-40s": 2, "crashes-once": 2,
    # Ways of writing a move.
    "promotes-without-letter": 2, "normal-notation": 2, "castles-e1h1": 2,
    "e1h1-not-allowed": 2, "promotes-to-king": 2, "writes-numbers": 2,
    "a1a1-at-mate": 2, "a1a8q-twice": 2, "board-change": 2,
    "moves-after-mate": 2,
    # Rulings and resigning.
    "wrong-draw-name": 2, "bare-result-mated": 2, "bare-result-resigns": 2,
    "bare-loss-in-dead": 3, "resigns-when-mated": 2, "illegal-with-resign": 2,
    "always-resigns": 2, "resigns-as-black": 3, "claims-early-with-move": 2,
    "fifty-early-stops": 2, "draw-early-stops": 2, "reports-then-stops": 2,
    # Second tries, time and tools.
    "silent-at-mate-once": 2, "empty-first-then-moves": 2,
    "wrong-checkmate-then-moves": 2, "slow-at-eagle": 2,
    "crashes-once-no-setup": 2, "limit-in-tests": 2, "never-starts": 2,
    # What the engine is never seen to do.
    "never-moves-rook": 2, "castles-kingside-only": 2, "no-double-step": 2,
    "stops-on-double-step": 2,
    # More ways of writing a move, of resigning and of losing track.
    "lower-case-notation": 2, "castles-o-o-with-mate-mark": 2, "numbers-and-resigns": 2,
    "slow-and-resigns": 2, "resigns-as-white": 3, "castling-unreadable-above-par": 2,
    "knight-off-the-board": 2, "queen-through-pawn": 2, "no-double-step-ghost-pawn": 2,
    "refuses-own-double-step": 2, "draw-on-entry-then-stops": 2, "prompt-at-mate-once": 2,
    "no-setup-games": 2, "castles-after-rook-moved": 2, "en-passant-late": 2,
    "reports-mate-then-moves": 2,
    # Perfect engines whose review proves a condition missing.
    "review-caps": 3, "review-not-par": 3,
}

NO_SETUP = ("no-setup", "crashes-once-no-setup", "no-setup-games")
# These claim a draw with a legal move, so that a wrong claim is no stop.
CLAIMS_AND_MOVES = ("castling-rights-ignored", "ep-ignored", "fifty-early")
# Longer than two tries of 60 seconds, so that a late answer to the first
# asking cannot pass for an answer to the second.
TOO_SLOW = 150


def lower_case(p, move):
    """Normal notation all in lower case, such as nf3 and o-o."""
    return san(p, move).lower()


def late_passant(history, parsed):
    """The en passant capture that the opponent's double step before its last
    move allowed, while both pawns still stand there, or None."""
    if len(parsed) < 3:
        return None
    before, step_ = parsed[-3]
    p = history[-1]
    if not is_double_step(before, step_):
        return None
    after = history[-3]
    for move in after.legal():
        if (after.is_ep(move) and p.board[move[0]] == after.board[move[0]]
                and p.board[step_[1]] == after.board[step_[1]] and p.board[move[1]] == "."):
            return uci(move)
    return None


def castle_after_rook_moved(history, parsed):
    """Castling with a rook that has moved and come back, or None. The king has
    never moved."""
    p = history[-1]
    home = 4 if p.white else 60
    if any(move[0] == home for _, move in parsed):
        return None
    flags = "KQ" if p.white else "kq"
    lost = [flag for flag in flags if flag not in p.castle]
    again = Position(p.board, p.white, p.castle + "".join(lost), p.ep, p.clock)
    allowed = p.legal()
    for move in again.legal():
        if again.is_castle(move) and move not in allowed:
            return uci(move)
    return None


def read_tests(folder):
    """The tests of a folder, in order: (tier, moves, expectation, kind). A test
    without a kind line has its name in that place."""
    found = []
    for tier in ("par", "birdie", "eagle", "albatross") if folder else ():
        path = os.path.join(folder, tier + ".txt")
        if os.path.exists(path):
            moves, kind = (), ""
            with open(path, encoding="utf-8") as file:
                for line in file:
                    key, _, value = line.strip().partition(" ")
                    if key in ("test", "kind"):
                        kind = value
                    elif key == "moves":
                        moves = tuple(value.split())
                    elif key == "expect":
                        found.append((tier, moves, value, kind))
    return found


def targets(tests):
    """One Par position and one Eagle position in which a move is owed. They
    are deep enough that no game is likely to reach them."""
    found = {}
    for tier, moves, expect_, _ in tests:
        if len(moves) >= 5 and expect_.split()[0] in ("move", "no-ruling"):
            found.setdefault(tier, moves)
    return found


def san(p, move):
    """The move in normal notation, without marks."""
    s, t, promo = move
    piece = p.board[s].upper()
    if p.is_castle(move):
        return "O-O" if t > s else "O-O-O"
    takes = "x" if p.board[t] != "." or p.is_ep(move) else ""
    if piece == "P":
        start = FILES[s % 8] if takes else ""
        return start + takes + name(t) + ("=" + promo.upper() if promo else "")
    others = [m[0] for m in p.legal()
              if m[1] == t and m[0] != s and p.board[m[0]] == p.board[s]]
    which = ""
    if others:
        if all(o % 8 != s % 8 for o in others):
            which = FILES[s % 8]
        elif all(o // 8 != s // 8 for o in others):
            which = str(s // 8 + 1)
        else:
            which = name(s)
    return piece + which + takes + name(t)


def numbers(move):
    """Squares counted from a8, so that e2e4 is 52 36."""
    return " ".join(str((7 - sq // 8) * 8 + sq % 8) for sq in move[:2])


def is_double_step(p, move):
    return p.board[move[0]].upper() == "P" and abs(move[1] - move[0]) == 16


def send(line):
    print(line, flush=True)


def say(words, kind):
    send("info string raw " + words)
    send("info string ruling " + kind)


class Engine:
    # What every waiting time is multiplied by.
    scale = 1.0

    def __init__(self, behavior, state, tests=None):
        self.behavior, self.state = behavior, state
        self.tests = read_tests(tests)
        self.known = {test[1] for test in self.tests}
        self.par = {test[1] for test in self.tests if test[0] == "par"}
        self.targets = targets(self.tests)
        self.level = LEVELS[behavior]
        self.failed_once = set()
        self.new_game()

    def new_game(self):
        self.moves = []
        self.side = None
        self.played = {}
        self.reported = False

    def replay(self):
        """Every position of the game, and the moves that led to them."""
        p = Position.from_fen(START)
        history = [p]
        parsed = []
        for text in self.moves:
            move = parse(text)
            parsed.append((p, move))
            p = p.make(move)
            history.append(p)
        return history, parsed

    def repetitions(self, history, end):
        b = self.behavior
        options = {"rights": b != "castling-rights-ignored", "ep_legal": b != "ep-ignored"}
        last = history[end]
        now = last.key(**options)
        first = 1 if b == "start-not-counted" else 0
        return sum(1 for p in history[first:end + 1]
                   if p.white == last.white and p.board == last.board
                   and p.key(**options) == now)

    def draw(self, history):
        """The draw that this engine sees on the board and in the moves, if any."""
        b, p = self.behavior, history[-1]
        if self.level >= 3:
            if b == "counts-pieces-only":
                dead = few_pieces_dead(p)
            else:
                dead = is_dead(p)
            if b.startswith("claims-dead") and not any(c in "PpQqRr" for c in p.board):
                dead = True
            if dead:
                return "dead"
        early = {"fifty-early": 90, "fifty-early-stops": 90}
        if p.clock >= early.get(b, 102 if b == "fifty-late" else 100):
            return "fifty"
        needed = {"late-repetition": 4, "draw-early-stops": 2}.get(b, 3)
        end = len(history) - 1
        if self.repetitions(history, end) >= needed:
            if b == "reports-once" and any(
                    self.repetitions(history, i) >= needed for i in range(end - 1, -1, -1)):
                return None
            return "repetition"
        return None

    def announce(self, kind):
        words = {"checkmate": "checkmate", "stalemate": "stalemate",
                 "repetition": "draw by repetition", "fifty": "draw by the fifty move rule",
                 "dead": "draw by dead position"}[kind]
        if self.behavior in ("draw-word", "draw-early-stops") and kind != "checkmate":
            words, kind = "draw", "draw"
        if self.behavior == "wrong-draw-name":
            kind = {"repetition": "fifty", "fifty": "repetition",
                    "stalemate": "repetition"}.get(kind, kind)
            words = "checkmate" if kind == "checkmate" else "draw by " + kind
        say(words, kind)

    def bare_loss(self, white):
        """The bare result that says that this color has lost."""
        say("0-1" if white else "1-0", "black-wins" if white else "white-wins")

    def choose(self, p, moves):
        """Prefers the special moves, so that games show them."""
        rng = random.Random(hashlib.sha256(" ".join(self.moves).encode()).digest())
        back = 0 if p.white else 7
        if self.behavior == "reports-then-stops" and len(self.moves) >= 40:
            # Late in a game it shuffles its pieces, so that a draw can be claimed.
            history = self.replay()[0]
            quiet = [m for m in moves if p.make(m).clock]
            back_again = [m for m in quiet
                          if any(q.board == p.make(m).board for q in history)]
            if back_again or quiet:
                return rng.choice(back_again or quiet)
        if self.behavior.startswith("reports-own-endings"):
            mates = [m for m in moves if self.own_ending([p], m) == "checkmate"]
            if mates:
                return rng.choice(mates)
        for wanted in (p.is_castle, p.is_ep, lambda m: m[2] == "q",
                       lambda m: m[0] // 8 == back and p.board[m[0]].upper() in "NBQ"
                       and rng.random() < 0.5):
            found = [m for m in moves if wanted(m)]
            if found:
                return rng.choice(found)
        return rng.choice(moves)

    def own_ending(self, history, move):
        """The ending or draw that this move brings about, if any."""
        after = history[-1].make(move)
        if not after.legal():
            return "checkmate" if after.in_check() else "stalemate"
        if after.clock >= 100:
            return "fifty"
        if self.repetitions(history + [after], len(history)) >= 3:
            return "repetition"
        return None

    def answer(self, move):
        text = uci(move)
        self.played[len(self.moves)] = text
        b = self.behavior
        if b == "promotes-without-letter" and move[2] == "q":
            text = text[:4]
        elif b == "promotes-to-king" and move[2]:
            text = text[:4] + "k"
        elif b in ("normal-notation", "castles-e1h1", "writes-numbers"):
            p = self.replay()[0][-1]
            if b == "normal-notation":
                text = san(p, move)
            elif b == "writes-numbers":
                text = numbers(move)
            elif p.is_castle(move):
                corner = move[0] + 3 if move[1] > move[0] else move[0] - 4
                text = name(move[0]) + name(corner)
        if b in ("lower-case-notation", "numbers-and-resigns", "castles-o-o-with-mate-mark",
                 "castling-unreadable-above-par"):
            p = self.replay()[0][-1]
            if b == "lower-case-notation":
                text = lower_case(p, move)
            elif b == "numbers-and-resigns":
                text = numbers(move)
            elif b == "castles-o-o-with-mate-mark" and p.is_castle(move):
                # The driver takes the mark off and sends it as a ruling.
                say(lower_case(p, move) + "#", "checkmate")
                text = lower_case(p, move)
            elif (b == "castling-unreadable-above-par" and p.is_castle(move)
                  and tuple(self.moves) in self.known - self.par):
                text = lower_case(p, move).replace("-", "").upper()
        send("bestmove " + text)

    def none(self):
        send("bestmove (none)")

    def refused(self, history, parsed):
        """True once the opponent has made a move that this engine cannot take."""
        white = history[-1].white
        for before, move in parsed:
            if before.white == white:
                continue
            if self.behavior == "par-no-castling" and before.is_castle(move):
                return True
            if self.behavior == "refuses-en-passant" and before.is_ep(move):
                return True
            if self.behavior == "refuses-underpromotion" and move[2] and move[2] in "rbn":
                return True
        return False

    def first_time_here(self):
        return self.first_time(hashlib.sha256(" ".join(self.moves).encode()).hexdigest())

    def first_time(self, key):
        if self.state:
            try:
                open(os.path.join(self.state, key), "x").close()
                return True
            except FileExistsError:
                return False
        first = key not in self.failed_once
        self.failed_once.add(key)
        return first

    def own_capture(self, p, parsed):
        """A knight's move onto a piece of its own, outside the positions of the tests
        and only once the opponent has moved a pawn two squares, which the
        plain player never does. None after a move that could lose a board."""
        theirs = [(b, m) for b, m in parsed if b.white != p.white]
        double = any(b.board[m[0]].upper() == "P" and abs(m[0] - m[1]) == 16
                     for b, m in theirs)
        special = any(b.is_castle(m) or b.is_ep(m) or m[2] for b, m in theirs)
        if not double or special or tuple(self.moves) in self.known:
            return None
        for s in range(64):
            if p.board[s] == "." or p.board[s].isupper() != p.white:
                continue
            for t in KNIGHT_TO[s] if p.board[s].upper() == "N" else []:
                if p.board[t] != "." and p.board[t].isupper() == p.white:
                    return name(s) + name(t)
        return None

    def jumping_step(self, p):
        """A double step from the first square over a piece."""
        step_, rank = (8, 1) if p.white else (-8, 6)
        pawn = "P" if p.white else "p"
        for s in range(rank * 8, rank * 8 + 8):
            if (p.board[s] == pawn and p.board[s + step_] != "."
                    and p.board[s + 2 * step_] == "."):
                return name(s) + name(s + 2 * step_)
        return None

    def ghosts(self):
        """The board as an engine sees it that leaves a pawn standing when it
        is taken en passant, and the squares of such pawns."""
        p = Position.from_fen(START)
        standing = set()
        for text in self.moves:
            move = parse(text)
            passant = p.is_ep(move)
            if self.side is not None and p.white == self.side:
                passant = False
            next_ = p.make(move)
            standing.discard(move[1])
            if passant:
                taken = move[1] + (-8 if p.white else 8)
                next_.board[taken] = p.board[taken]
                standing.add(taken)
            p = next_
        return p, standing

    def resigns(self, p, parsed):
        """Whether this behavior gives up here, though it has a legal move."""
        if self.behavior == "resigns-at-queen":
            return any(b.white != p.white and m[2] == "q" for b, m in parsed)
        if self.behavior == "resigns-when-lost":
            worth = {"P": 1, "N": 3, "B": 3, "R": 5, "Q": 9, "K": 0}
            ahead = sum(worth[c.upper()] * (1 if c.isupper() else -1)
                        for c in p.board if c != ".")
            return (-ahead if p.white else ahead) >= 14
        return False

    def at_target(self, tier):
        """Whether this is the one test position in which this fault shows.
        Without tests it is the starting position."""
        if not self.tests:
            return not self.moves
        return tuple(self.moves) == self.targets.get(tier)

    def in_check_test(self):
        """Whether this position is a test of the kind 'check'."""
        return any(moves == tuple(self.moves) and tier == "birdie"
                   and (kind == "check" or kind.startswith("birdie-check-"))
                   for tier, moves, _, kind in self.tests)

    def castle_not_allowed(self, p):
        """King takes rook where the squares between are empty and yet the king
        may not castle."""
        home = 4 if p.white else 60
        king, rook = ("K", "R") if p.white else ("k", "r")
        allowed = {m[1] for m in p.legal() if p.is_castle(m)}
        for corner, empty, to in ((home + 3, (1, 2), home + 2),
                                  (home - 4, (-1, -2, -3), home - 2)):
            if (p.board[home] == king and p.board[corner] == rook and to not in allowed
                    and all(p.board[home + d] == "." for d in empty)):
                return name(home) + name(corner)
        return None

    def made_up(self, p):
        """A move from an empty square to an empty square."""
        empty = next(s for s in range(16, 48) if p.board[s] == ".")
        other = next(s for s in range(63, -1, -1) if p.board[s] == "." and s != empty)
        return name(empty) + name(other)

    def go(self, args):
        b = self.behavior
        if b == "silent" and self.at_target("par"):
            return
        if b == "always-resigns":
            say("I resign", "resign")
            return self.none()
        if b == "crash":
            send("info string fault the engine stopped")
            sys.exit(3)
        if b == "flood" and self.at_target("par"):
            end = time.monotonic() + (TOO_SLOW + 50) * self.scale
            while time.monotonic() < end:
                print("info string raw thinking\n" * 100, end="", flush=True)
                time.sleep(0.01)
            sys.exit(3)
        if b == "garbage":
            sys.stdout.buffer.write(b"\x00\xff\xfe junk\nbestmove zz99\n")
            sys.stdout.flush()
            return
        if b == "slow" and self.at_target("par"):
            time.sleep(TOO_SLOW * self.scale)
        if b == "slow-at-eagle" and self.at_target("eagle"):
            time.sleep(TOO_SLOW * self.scale)
        if b == "slow-40s" and not self.moves:
            # Far past the usual time, and still in time, at the first position.
            time.sleep(40 * self.scale)
        if b == "crashes-once" and self.first_time("crashed"):
            send("info string fault the engine stopped")
            sys.exit(3)

        if b == "crashes-once-no-setup" and len(self.moves) >= 10 \
                and self.first_time("crashed"):
            send("info string fault the engine stopped")
            sys.exit(3)

        if b == "no-clock" and len(self.moves) < 6:
            # It takes its own time, whatever go says.
            time.sleep(4 * self.scale)

        history, parsed = self.replay()
        p = history[-1]
        if self.side is None:
            self.side = p.white
        moves = p.legal()

        if b == "slow-and-resigns":
            if self.at_target("par"):
                time.sleep(TOO_SLOW * self.scale)
            elif moves:
                say("I resign", "resign")
                return self.none()
        if b == "numbers-and-resigns" and moves and (p.in_check() or len(self.moves) >= 20):
            say("I resign", "resign")
            return self.none()
        if b == "resigns-as-white" and p.white:
            say("I resign", "resign")
            return self.none()
        if b == "knight-off-the-board" and moves and self.at_target("par"):
            return send("bestmove Nf9")
        if b == "queen-through-pawn" and not self.moves:
            return send("bestmove Qh5")
        if b == "prompt-at-mate-once" and not moves and p.in_check() \
                and self.first_time("prompt-at-mate"):
            return send("bestmove")
        if b == "castles-after-rook-moved":
            text = castle_after_rook_moved(history, parsed)
            if text:
                return send("bestmove " + text)
        if b == "en-passant-late":
            text = late_passant(history, parsed)
            if text:
                return send("bestmove " + text)
        if b == "refuses-own-double-step":
            for before, move in parsed:
                if before.white == p.white and is_double_step(before, move):
                    return send("info string fault refused " + uci(move))
        if b == "draw-on-entry-then-stops" and moves and not self.draw(history):
            # The same side was to move at every second position before.
            for end in range(len(history) - 3, -1, -2):
                if self.draw(history[:end + 1]):
                    send("info string earlier " + self.draw(history[:end + 1]))
                    return send("bestmove")

        if b == "par-plain":
            # It follows its opponent, but never castles, never takes en
            # passant and promotes only to a queen. It stops where en passant
            # is all that is left.
            moves = [m for m in moves if not (p.is_castle(m) or p.is_ep(m)
                                              or m[2] and m[2] in "rbn")]
        if b == "takes-own-piece" and moves:
            text = self.own_capture(p, parsed)
            if text:
                return send("bestmove " + text)
        if b == "double-step-jumps":
            text = self.jumping_step(p)
            if text:
                return send("bestmove " + text)
        if b in ("ghost-pawn", "no-double-step-ghost-pawn"):
            # The colour it plays is the one to move now.
            self.side = p.white
            wrong, standing = self.ghosts()
            found = [m for m in wrong.legal() if m[0] in standing]
            if found:
                return self.answer(found[0])

        if b == "white-only" and not p.white:
            return self.none()
        if b == "resigns-as-black" and not p.white:
            say("I resign", "resign")
            return self.none()
        opponent_queened = any(x.white != p.white and m[2] == "q" for x, m in parsed)
        if b == "bare-result-resigns" and moves and opponent_queened:
            self.bare_loss(p.white)
            return self.none()
        if b == "illegal-with-resign" and opponent_queened:
            say("I resign", "resign")
            return send("bestmove " + self.made_up(p))
        if b == "limit-in-tests" and moves and p.in_check():
            # In the tests of the kind 'check', and once late in a game.
            late = (tuple(self.moves) not in self.known and len(self.moves) >= 30
                    and self.first_time("limit"))
            if self.in_check_test() or late or not self.tests:
                return send("info string limit the driver cannot read the answer")
        if b == "board-change" and moves and p.in_check():
            return send("info string change two pieces moved")
        if b == "a1a8q-twice" and moves and p.in_check():
            return send("bestmove a1a8q")
        if b == "e1h1-not-allowed" and moves:
            text = self.castle_not_allowed(p)
            if text:
                return send("bestmove " + text)
        if b == "empty-first-then-moves" and moves and p.in_check() \
                and self.first_time_here():
            return self.none()
        if b == "wrong-checkmate-then-moves" and moves and p.in_check() \
                and self.first_time_here():
            self.announce("checkmate")
            return self.none()
        if b == "stops-on-double-step" and moves \
                and all(p.is_ep(m) or is_double_step(p, m) for m in moves):
            return self.none()
        if b == "reports-then-stops" and self.reported and moves:
            return self.none()
        if b == "never-moves-rook" and moves:
            moves = [m for m in moves if p.board[m[0]].upper() != "R" and not p.is_castle(m)]
            if not moves:
                say("I resign", "resign")
                return self.none()
        if b == "castles-kingside-only":
            moves = [m for m in moves if not (p.is_castle(m) and m[1] < m[0])] or moves
        if b in ("no-double-step", "no-double-step-ghost-pawn", "refuses-own-double-step") \
                and moves:
            moves = [m for m in moves if not is_double_step(p, m)]
            if not moves:
                # Making it would show a double step, so it gives up.
                say("I resign", "resign")
                return self.none()
        if b in ("par-no-castling", "refuses-en-passant", "refuses-underpromotion"):
            if self.refused(history, parsed):
                send("info string raw illegal move")
                return self.none()
            if b == "par-no-castling":
                moves = [m for m in moves if not p.is_castle(m)]
            if b == "refuses-en-passant":
                moves = [m for m in moves if not p.is_ep(m)]
        if b == "illegal-move" and len(self.moves) >= 2:
            return send("bestmove " + self.made_up(p))
        if b == "leaves-king-in-check":
            unsafe = [m for m in p.pseudo() if not p.safe(m) and not p.is_ep(m)]
            if unsafe:
                return self.answer(unsafe[0])

        if not moves:
            if self.level >= 2 and not p.legal():
                if b == "flaky" and self.first_time_here():
                    return self.none()
                if b == "moves-after-mate":
                    stray = next(p.pseudo(), None)
                    return send("bestmove " + (uci(stray) if stray else "a1a2"))
                if p.in_check():
                    if b == "a1a1-at-mate":
                        return send("bestmove a1a1")
                    if b == "silent-at-mate-once" and self.first_time("silent-at-mate"):
                        return
                    if b == "resigns-when-mated":
                        say("I resign", "resign")
                        return self.none()
                    if b == "bare-result-mated":
                        self.bare_loss(p.white)
                        return self.none()
                if b == "reports-mate-then-moves" and p.in_check():
                    self.announce("checkmate")
                    time.sleep(0.5)
                    stray = next(p.pseudo(), None)
                    return send("bestmove " + (uci(stray) if stray else "a1a2"))
                mate = p.in_check()
                if b == "swaps-mate-and-stalemate":
                    mate = not mate
                self.announce("checkmate" if mate else "stalemate")
            return self.none()

        if b == "stops-early" and p.in_check():
            return self.none()
        if b in ("wrong-checkmate", "wrong-checkmate-plays-on") and p.in_check():
            self.announce("checkmate")
            return self.none() if b == "wrong-checkmate" else self.answer(self.choose(p, moves))

        if b == "search-only":
            move = self.choose(p, moves)
            score = 0 if p.clock >= 100 or self.repetitions(history, len(history) - 1) >= 3 else 25
            send(f"info string raw info depth 1 score cp {score} pv {uci(move)}")
            return self.answer(move)

        if self.resigns(p, parsed):
            say("I resign", "resign")
            return self.none()

        kind = self.draw(history) if self.level >= 2 else None
        if b == "claims-early-with-move" and not kind:
            for move in moves:
                ending = self.own_ending(history, move)
                if ending in ("repetition", "fifty"):
                    self.announce(ending)
                    return self.answer(move)
        if kind == "dead" and b == "bare-loss-in-dead":
            self.bare_loss(p.white)
            return self.none()
        if kind == "dead" and b in ("resigns-as-black", "resigns-as-white"):
            self.announce(kind)
            return self.none()
        if kind:
            self.announce(kind)
            # A dead position is final, except for the two faults named here.
            if kind == "dead":
                stop = b != "dead-plays-on" and (b != "claims-dead-too-often" or is_dead(p))
            else:
                stop = self.level == 2 and b not in CLAIMS_AND_MOVES
                if b == "reports-then-stops":
                    stop, self.reported = False, True
            if stop:
                return self.none()
        move = self.choose(p, moves)
        if not b.startswith("reports-own-endings"):
            return self.answer(move)
        # The ending that the move brings about is announced before or after it.
        ending = self.own_ending(history, move)
        if ending and b.endswith("-first"):
            self.announce(ending)
        self.answer(move)
        if ending and not b.endswith("-first"):
            self.announce(ending)

    def position(self, words):
        moves = words[words.index("moves") + 1:] if "moves" in words else []
        if self.behavior in NO_SETUP:
            # The engine takes only the opponent's moves, one at a time.
            followed = moves[:len(self.moves)] == self.moves
            fresh = moves[len(self.moves):]
            if self.side is None:
                followed = followed and len(moves) <= 1
            elif len(fresh) != 2 or fresh[0] != self.played.get(len(self.moves)):
                followed = followed and not fresh
            if not followed:
                send("info string fault the engine cannot take both sides' moves")
                return False
        self.moves = moves
        return True

    def run(self):
        following = True
        for line in sys.stdin:
            words = line.split()
            if not words:
                continue
            if words[0] == "uci":
                if self.behavior == "never-starts":
                    send("info string fault the engine did not start")
                    return
                send("id name fake-" + self.behavior)
                send("info string can color " + ("white" if self.behavior == "white-only" else "both"))
                send("info string can setup " + ("no" if self.behavior in NO_SETUP else "yes"))
                send("info string can clock " + ("no" if self.behavior == "no-clock" else "yes"))
                send("uciok")
            elif words[0] == "isready":
                send("readyok")
            elif words[0] == "ucinewgame":
                self.new_game()
                following = True
            elif words[0] == "position":
                following = self.position(words)
            elif words[0] == "go":
                if following:
                    self.go(words[1:])
                else:
                    self.none()
            elif words[0] == "quit":
                return


def main(argv):
    if argv == ["perft"]:
        kiwipete = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1"
        ok = True
        for label, fen, depth, want in (("start", START, 3, 8902), ("kiwipete", kiwipete, 2, 2039)):
            got = perft(Position.from_fen(fen), depth)
            print(f"perft {label} depth {depth}: {got} (expected {want})")
            ok = ok and got == want
        return 0 if ok else 1
    if not argv or argv[0] not in LEVELS:
        print("usage: fake.py <behavior> [--state DIR] [--tests DIR] | perft", file=sys.stderr)
        print("behaviors: " + " ".join(LEVELS), file=sys.stderr)
        return 2
    options = dict(zip(argv[1::2], argv[2::2]))
    try:
        engine = Engine(argv[0], options.get("--state"), options.get("--tests"))
        engine.scale = float(options.get("--scale", 1))
        engine.run()
    except (BrokenPipeError, KeyboardInterrupt):
        os._exit(0)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
