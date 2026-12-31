# SPDX-License-Identifier: MIT
"""A small set of chess rules, written from the FIDE Laws, for building and checking tests.

Squares are 0 to 63, a1 = 0, h8 = 63. White pieces are upper case.
"""

import random
from collections import namedtuple
from heapq import heappop, heappush

FILES = "abcdefgh"
NAMES = [f + str(r) for r in range(1, 9) for f in FILES]
SQUARE = {name: i for i, name in enumerate(NAMES)}
START_FEN = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"

# rook home -> right that goes with it
ROOK_RIGHT = {0: "Q", 7: "K", 56: "q", 63: "k"}


def _steps(deltas):
    table = []
    for s in range(64):
        f, r = s % 8, s // 8
        table.append([(r + dr) * 8 + f + df for df, dr in deltas
                      if 0 <= f + df < 8 and 0 <= r + dr < 8])
    return table


def _rays(deltas):
    table = []
    for s in range(64):
        rays = []
        for df, dr in deltas:
            ray, f, r = [], s % 8 + df, s // 8 + dr
            while 0 <= f < 8 and 0 <= r < 8:
                ray.append(r * 8 + f)
                f, r = f + df, r + dr
            if ray:
                rays.append(ray)
        table.append(rays)
    return table


ORTHOGONAL = [(1, 0), (-1, 0), (0, 1), (0, -1)]
DIAGONAL = [(1, 1), (1, -1), (-1, 1), (-1, -1)]
KNIGHT = _steps([(1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2)])
KING = _steps(ORTHOGONAL + DIAGONAL)
ROOK = _rays(ORTHOGONAL)
BISHOP = _rays(DIAGONAL)
QUEEN = [ROOK[s] + BISHOP[s] for s in range(64)]
# PAWN_TAKES[color][square]: squares that a pawn of that color attacks
PAWN_TAKES = {"w": _steps([(1, 1), (-1, 1)]), "b": _steps([(1, -1), (-1, -1)])}

Move = namedtuple("Move", "start end promo kind")  # kind: "", "double", "ep", "castle"


def uci(move):
    return NAMES[move.start] + NAMES[move.end] + move.promo


def other(color):
    return "b" if color == "w" else "w"


def color_of(piece):
    return "w" if piece.isupper() else "b"


def square_color(square):
    """0 for a dark square, 1 for a light one."""
    return (square % 8 + square // 8) % 2


class Position:
    __slots__ = ("board", "turn", "rights", "ep", "halfmove", "_legal")

    def __init__(self, board, turn, rights, ep, halfmove):
        self.board, self.turn, self.rights = board, turn, rights
        self.ep, self.halfmove = ep, halfmove
        self._legal = None

    @classmethod
    def from_fen(cls, fen=START_FEN):
        parts = fen.split()
        board = ["."] * 64
        for i, row in enumerate(parts[0].split("/")):
            f = 0
            for char in row:
                if char.isdigit():
                    f += int(char)
                else:
                    board[(7 - i) * 8 + f] = char
                    f += 1
        rights = "" if parts[2] == "-" else parts[2]
        ep = None if parts[3] == "-" else SQUARE[parts[3]]
        halfmove = int(parts[4]) if len(parts) > 4 else 0
        return cls("".join(board), parts[1], rights, ep, halfmove)

    def attackers(self, square, color):
        """Squares of the pieces of `color` that attack `square`."""
        board = self.board
        white = color == "w"
        pawn, knight, king, rook, bishop, queen = "PNKRBQ" if white else "pnkrbq"
        found = [s for s in PAWN_TAKES[other(color)][square] if board[s] == pawn]
        found += [s for s in KNIGHT[square] if board[s] == knight]
        found += [s for s in KING[square] if board[s] == king]
        for rays, sliders in ((ROOK[square], (rook, queen)), (BISHOP[square], (bishop, queen))):
            for ray in rays:
                for s in ray:
                    if board[s] != ".":
                        if board[s] in sliders:
                            found.append(s)
                        break
        return found

    def attacked(self, square, color, board=None):
        """Like bool(attackers(...)), but stops at the first one."""
        board = board or self.board
        white = color == "w"
        pawn, knight, king, rook, bishop, queen = "PNKRBQ" if white else "pnkrbq"
        for s in KNIGHT[square]:
            if board[s] == knight:
                return True
        for rays, a in ((ROOK[square], rook), (BISHOP[square], bishop)):
            for ray in rays:
                for s in ray:
                    piece = board[s]
                    if piece != ".":
                        if piece == a or piece == queen:
                            return True
                        break
        for s in PAWN_TAKES["b" if white else "w"][square]:
            if board[s] == pawn:
                return True
        for s in KING[square]:
            if board[s] == king:
                return True
        return False

    def king(self, color):
        return self.board.index("K" if color == "w" else "k")

    def checkers(self):
        return self.attackers(self.king(self.turn), other(self.turn))

    def in_check(self):
        return self.attacked(self.king(self.turn), other(self.turn))

    def pseudo_moves(self):
        board, turn = self.board, self.turn
        white = turn == "w"
        forward, home, last = (8, 1, 7) if white else (-8, 6, 0)
        for s, piece in enumerate(board):
            if piece == "." or piece.isupper() != white:
                continue
            kind = piece.upper()
            if kind == "P":
                targets = []
                ahead = s + forward
                if board[ahead] == ".":
                    targets.append((ahead, ""))
                    if s // 8 == home and board[ahead + forward] == ".":
                        targets.append((ahead + forward, "double"))
                for t in PAWN_TAKES[turn][s]:
                    if board[t] != "." and board[t].isupper() != white:
                        targets.append((t, ""))
                    elif t == self.ep:
                        targets.append((t, "ep"))
                for t, how in targets:
                    if t // 8 == last:
                        for promo in "qrbn":
                            yield Move(s, t, promo, how)
                    else:
                        yield Move(s, t, "", how)
            elif kind in "NK":
                for t in (KNIGHT if kind == "N" else KING)[s]:
                    if board[t] == "." or board[t].isupper() != white:
                        yield Move(s, t, "", "")
            else:
                table = ROOK if kind == "R" else BISHOP if kind == "B" else QUEEN
                for ray in table[s]:
                    for t in ray:
                        if board[t] == ".":
                            yield Move(s, t, "", "")
                            continue
                        if board[t].isupper() != white:
                            yield Move(s, t, "", "")
                        break
        yield from self._castles()

    def _castles(self):
        board, enemy = self.board, other(self.turn)
        base = 0 if self.turn == "w" else 56
        king, rook = ("K", "R") if self.turn == "w" else ("k", "r")
        for right, rook_file, empty, path in (("K", 7, (5, 6), (4, 5, 6)),
                                              ("Q", 0, (1, 2, 3), (4, 3, 2))):
            if (right if self.turn == "w" else right.lower()) not in self.rights:
                continue
            if board[base + 4] != king or board[base + rook_file] != rook:
                continue
            if any(board[base + f] != "." for f in empty):
                continue
            if any(self.attacked(base + f, enemy) for f in path):
                continue
            yield Move(base + 4, base + path[2], "", "castle")

    def apply(self, move):
        board = list(self.board)
        piece = board[move.start]
        capture = board[move.end] != "." or move.kind == "ep"
        board[move.start] = "."
        if move.promo:
            board[move.end] = move.promo.upper() if self.turn == "w" else move.promo
        else:
            board[move.end] = piece
        ep = None
        if move.kind == "ep":
            board[move.end + (-8 if self.turn == "w" else 8)] = "."
        elif move.kind == "double":
            ep = (move.start + move.end) // 2
        elif move.kind == "castle":
            row = move.start - 4
            a, b = (row + 7, row + 5) if move.end % 8 == 6 else (row, row + 3)
            board[b], board[a] = board[a], "."
        rights = self.rights
        if rights:
            lost = ""
            if piece == "K":
                lost = "KQ"
            elif piece == "k":
                lost = "kq"
            lost += ROOK_RIGHT.get(move.start, "") + ROOK_RIGHT.get(move.end, "")
            if lost:
                rights = "".join(c for c in rights if c not in lost)
        halfmove = 0 if capture or piece in "Pp" else self.halfmove + 1
        return Position("".join(board), other(self.turn), rights, ep, halfmove)

    def legal(self):
        if self._legal is None:
            board = list(self.board)
            enemy = other(self.turn)
            home = self.king(self.turn)
            found = []
            for move in self.pseudo_moves():
                start, end = move.start, move.end
                if move.kind == "castle":  # the whole path was checked already
                    found.append(move)
                    continue
                piece, victim = board[start], board[end]
                board[start], board[end] = ".", piece
                if move.kind == "ep":
                    beside = end + (-8 if self.turn == "w" else 8)
                    taken, board[beside] = board[beside], "."
                if not self.attacked(end if start == home else home, enemy, board):
                    found.append(move)
                board[start], board[end] = piece, victim
                if move.kind == "ep":
                    board[beside] = taken
            self._legal = found
        return self._legal

    def parse(self, text):
        for move in self.legal():
            if uci(move) == text:
                return move
        raise ValueError(f"illegal move {text}")

    def is_capture(self, move):
        return self.board[move.end] != "." or move.kind == "ep"

    def checkmate(self):
        return self.in_check() and not self.legal()

    def stalemate(self):
        return not self.in_check() and not self.legal()

    def key(self):
        """Identity of a position for repetition (Article 9.2.3)."""
        ep = self.ep
        if ep is not None and not any(m.kind == "ep" for m in self.legal()):
            ep = None
        return (self.board, self.turn, self.rights, ep)


def perft(position, depth):
    if depth == 0:
        return 1
    if depth == 1:
        return len(position.legal())
    return sum(perft(position.apply(m), depth - 1) for m in position.legal())


def replay(moves, start=None):
    """All positions of a game, from the first to the last."""
    positions = [start or Position.from_fen()]
    for text in moves:
        positions.append(positions[-1].apply(positions[-1].parse(text)))
    return positions


def counts(positions):
    """For each ply, how often its position has occurred so far."""
    seen, result = {}, []
    for p in positions:
        k = p.key()
        seen[k] = seen.get(k, 0) + 1
        result.append(seen[k])
    return result


# Searching for checkmate, and proving that there is none

def _distance(a, b):
    return max(abs(a % 8 - b % 8), abs(a // 8 - b // 8))


def _promise(position):
    """Lower is closer to a checkmate that both sides help to reach."""
    board = position.board
    best = 10 ** 9
    for loser in "wb":
        king = position.king(loser)
        f, r = king % 8, king // 8
        score = 6 * (min(f, 7 - f) + min(r, 7 - r))
        for s, piece in enumerate(board):
            if piece in ".Kk":
                continue
            score += _distance(s, king)
            if piece in "Pp":
                score += 4 * ((7 - s // 8) if piece == "P" else s // 8)
        score += 2 * _distance(position.king(other(loser)), king)
        best = min(best, score)
    return best


def mating_line(start, limit=60000, seed="mate"):
    """A series of legal moves from `start` that ends in checkmate, or None."""
    if start.checkmate():
        return []
    rng = random.Random(seed)
    for _ in range(60):
        p, line = start, []
        for _ in range(40):
            moves = p.legal()
            if not moves:
                break
            for m in moves:
                if p.apply(m).checkmate():
                    return line + [uci(m)]
            m = rng.choice(moves)
            line.append(uci(m))
            p = p.apply(m)
    queue, seen, order = [(0, 0, start, [])], {(start.board, start.turn)}, 0
    while queue and len(seen) < limit:
        _, _, p, line = heappop(queue)
        for m in p.legal():
            child = p.apply(m)
            k = (child.board, child.turn)
            if k in seen:
                continue
            seen.add(k)
            if child.in_check() and not child.legal():
                return line + [uci(m)]
            order += 1
            heappush(queue, (_promise(child) + len(line) // 4, order, child, line + [uci(m)]))
    return None


def _minor_can_mate(piece):
    """Look at every arrangement of king and one minor piece against a lone king."""
    squares = range(64)
    table = KNIGHT if piece == "N" else BISHOP
    for bk in squares:
        if piece == "N":
            givers = table[bk]
        else:
            givers = [s for ray in table[bk] for s in ray]
        for minor in givers:
            for wk in squares:
                if wk in (bk, minor) or wk in KING[bk]:
                    continue
                board = ["."] * 64
                board[bk], board[wk], board[minor] = "k", "K", piece
                if Position("".join(board), "b", "", None, 0).checkmate():
                    return True
    return False


_MINOR = {}


def dead_by_material(position):
    """A reason why no checkmate can ever happen with these pieces, or None.

    Bare kings, and king and knight against king, are settled by looking at every
    arrangement. Bishops on one color only: the mated king would be in check, so on
    that color. Its neighbors of the other color cannot hold or be attacked by a
    bishop, and no king can cover two of them that are at right angles without
    touching the mated king. So one of them is always free.
    """
    rest = [(s, p) for s, p in enumerate(position.board) if p not in ".Kk"]
    if not rest:
        return "bare kings"
    if len(rest) == 1 and rest[0][1] in "Nn":
        if "N" not in _MINOR:
            _MINOR["N"] = _minor_can_mate("N")
        return None if _MINOR["N"] else "king and knight against king"
    if all(p in "Bb" for _, p in rest) and len({square_color(s) for s, _ in rest}) == 1:
        return "bishops on one color only"
    return None


def prove_dead(start, limit=400000):
    """Search every position that can follow `start`.

    True: no checkmate can happen. False: one can. None: the search grew too large.
    Castling rights and the en passant square are part of the searched positions.
    Repetition and move counts are left out, as they do not decide whether a position is dead.
    """
    stack, seen = [start], {(start.board, start.turn, start.rights, start.ep)}
    while stack:
        p = stack.pop()
        if dead_by_material(p):
            continue
        moves = p.legal()
        if not moves:
            if p.in_check():
                return False
            continue
        for m in moves:
            child = p.apply(m)
            k = (child.board, child.turn, child.rights, child.ep)
            if k not in seen:
                seen.add(k)
                stack.append(child)
        if len(seen) > limit:
            return None
    return True


# A short search on material, to show that one move is better than every other

VALUE = {"p": 1, "n": 3, "b": 3, "r": 5, "q": 9, "k": 0}
MATED = 1000


def balance(position):
    """The material of the player to move, less that of the opponent."""
    total = 0
    for piece in position.board:
        if piece != ".":
            value = VALUE[piece.lower()]
            total += value if color_of(piece) == position.turn else -value
    return total


def _gain(position, move):
    """For ordering: captures and promotions first, the largest first."""
    victim = position.board[move.end]
    taken = VALUE[victim.lower()] if victim != "." else (1 if move.kind == "ep" else 0)
    if move.promo:
        taken += VALUE[move.promo] - 1
    return 10 * taken - VALUE[position.board[move.start].lower()] if taken else -100


def search(position, depth, alpha=-10 * MATED, beta=10 * MATED):
    """The best material that the player to move can force in `depth` half-moves.

    Captures and replies to check are followed further, so that no exchange is cut short.
    """
    moves = position.legal()
    check = position.in_check()
    if not moves:
        return -MATED - depth if check else 0
    if depth <= 0 and not check:
        alpha = max(alpha, balance(position))
        if alpha >= beta:
            return alpha
        moves = [m for m in moves if _gain(position, m) > -100]
    for move in sorted(moves, key=lambda m: -_gain(position, m)):
        alpha = max(alpha, -search(position.apply(move), depth - 1, -beta, -alpha))
        if alpha >= beta:
            break
    return alpha


def only_best_castle(position, castle, kind, depth=3):
    """Whether `castle` does what `kind` says and no other move does as well.

    "mate": it is checkmate, and no other move is.
    "wins": it gives check and wins at least 3 points; no other move wins more than 1.
    The points are 1 for a pawn, 3 for a knight or bishop, 5 for a rook and 9 for a queen.
    Each move is followed by `depth` half-moves and then by the captures.
    """
    others = [m for m in position.legal() if m != castle]
    after = position.apply(castle)
    if kind == "mate":
        return after.checkmate() and not any(position.apply(m).checkmate() for m in others)
    now = balance(position)
    value = -search(after, depth)
    if not after.in_check() or value < now + 3:
        return False
    limit = min(now + 1, value - 2)
    # A search with a narrow window only asks whether the move does better than `limit`.
    return all(-search(position.apply(m), depth, -limit - 1, -limit) <= limit for m in others)
