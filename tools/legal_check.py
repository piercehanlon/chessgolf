#!/usr/bin/env python3
"""Checks every move in the records of official runs again, with the rules in
tests/tools/chessrules.py, which share no code with the marker. Also counts moves after checkmate or stalemate.

usage: python3 -I legal_check.py <result folder>..."""
import glob
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tests", "tools"))
from chessrules import Position, uci  # noqa: E402

KNOWN = {}
ROOK = {"e1h1": "e1g1", "e1a1": "e1c1", "e8h8": "e8g8", "e8a8": "e8c8"}


def names(m):
    """The ways to write a move that rules 1.1 accept: a promotion without a letter is a queen,
    and castling may be written as the king moving onto its own rook, or as O-O and O-O-O."""
    text = uci(m)
    out = {text}
    if text.endswith("q") and len(text) == 5:
        out.add(text[:4])
    if m.kind == "castle":
        out |= {a for a, b in ROOK.items() if b == text}
        side = "O-O" if text[2] == "g" else "O-O-O"
        out |= {side, side.lower(), side.replace("O", "0")}
    return out


def normal(p, legal):
    """The legal moves in normal notation (Nf3, exd5, R1a3, e8=Q), each text only if it fits one
    move. It is read without its signs for a capture and check, see plain()."""
    found = {}
    for m in legal:
        text = uci(m)
        kind = p.board[m.start].upper()
        if kind == "P":
            new = text[4:].upper()
            ways = {text[2:4], text[0] + text[2:4]} if text[0] == text[2] else {text[0] + text[2:4]}
            ways = {w + new for w in ways}
        else:
            ways = {kind + part + text[2:4] for part in ("", text[0], text[1], text[:2])}
        for w in ways:
            found.setdefault("san " + w, set()).add(text)
    return {w for w, moves in found.items() if len(moves) == 1}


def plain(text):
    """A text in normal notation without its signs for a capture, a promotion and check."""
    return "san " + text.rstrip("+#").replace("x", "").replace("=", "")


def position(moves):
    """The position after the moves and its legal moves; None if a move before was illegal. The
    first entry is the FEN line of the start, or "" for the usual start."""
    if moves not in KNOWN:
        if len(moves) == 1:
            p = Position.from_fen(moves[0]) if moves[0] else Position.from_fen()
        else:
            before = position(moves[:-1])
            found = before and [m for m in before[0].legal() if moves[-1] in names(m)]
            if not found:
                KNOWN[moves] = None
                return None
            p = before[0].apply(found[0])
        legal = p.legal()
        KNOWN[moves] = p, {n for m in legal for n in names(m)} | normal(p, legal)
    return KNOWN[moves]


bad_total = 0
sys.setrecursionlimit(10000)
for folder in sys.argv[1:]:
    count, bad = {}, []
    for path in sorted(glob.glob(os.path.join(folder, "records", "*.txt"))):
        KNOWN.clear()
        name = os.path.basename(path)[:-4]
        tier = name.split("-")[0]
        now = ("",)
        for line in open(path, errors="replace"):
            word = line.split()[1:]
            if word[:2] == [">", "position"]:
                rest = word[word.index("moves") + 1:] if "moves" in word else []
                now = ("" if word[2] == "startpos" else " ".join(word[3:9]), *rest)
            elif word[:2] == ["<", "bestmove"]:
                move, c = word[2] if len(word) > 2 else "(none)", count.setdefault(tier, [0, 0, 0])
                here = position(now)
                if here is None:
                    bad.append((name, move, "position not understood"))
                elif move in ("(none)", "0000"):
                    c[1] += 1
                elif move.rstrip("+#") in here[1] or plain(move) in here[1]:
                    c[0] += 1
                else:
                    bad.append((name, move, "illegal" if here[1] else "a move after the end of the game"))
                c[2] += here is not None and not here[1]
    text = "; ".join(f"{t}: {c[0]} legal moves, {c[1]} without a move, {c[2]} asked after the end" for t, c in count.items())
    print(os.path.basename(folder.rstrip("/")), "ILLEGAL OR UNCLEAR:" if bad else "no illegal move.", len(bad), "|", text)
    for b in bad[:10]:
        print("   ", *b)
    bad_total += len(bad)
sys.exit(bool(bad_total))
