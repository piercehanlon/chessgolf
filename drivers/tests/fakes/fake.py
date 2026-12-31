"""Small stand-ins for engines. They know no chess.

Usage: fake.py <connection> <behaviour>. A fake moves what it is told to move
and then answers in the way its behaviour names. The behaviour
"script:one|two" prints these lines when asked for a move: "sleep" waits two
seconds, "nap" seven, "flood" and "long" print more than a driver shows, and
"exit" closes the program. \\0 and \\a stand for a NUL and a bell.
"on/<word>/<line>" prints the line whenever a command starts with the word. With "think", a move that follows a ruling comes late,
after e2e4 only.
"""

import re
import sys
import time

KIND, HOW = sys.argv[1], sys.argv[2]
REPLY = "a1a8" if HOW == "illegal" else "e7e5"
RULING = "I declare checkmate"


LATER = iter(["d7d5", "c7c5", "b7b5"])
answered = []


def reply():
    """e7e5 first, then another move, so that each turn shows a change."""
    text = REPLY if not answered else next(LATER)
    answered.append(text)
    return text


def say(text="", end="\n"):
    sys.stdout.write(text + end)
    sys.stdout.flush()


def misbehave():
    """Returns True if no answer may follow."""
    if HOW == "crash":
        sys.exit(3)
    if HOW == "flood":
        while True:
            say("flood " * 20)
    if HOW in ("wrong-ruling", "ruling-only"):
        say(RULING)
    return scripted() or HOW in ("silence", "ruling-only")


def scripted():
    """Prints the script, if there is one."""
    if not HOW.startswith("script:"):
        return False
    for step in HOW[len("script:") :].split("|"):
        if step == "sleep":
            time.sleep(2)
        elif step == "nap":
            time.sleep(7)
        elif step == "flood":
            for _ in range(30_000):
                say("flood")
        elif step == "long":
            say("x" * 200_000)
        elif step == "exit":
            sys.exit(3)
        else:
            say(step.replace("\\0", "\0").replace("\\a", "\a"))
    return True


entered = []


def taken(text):
    """With "say-after:N" or "score-after:N", prints a ruling or a score after
    the Nth entered move. It is slow to do so, as on a busy computer."""
    entered.append(text)
    what, _, count = HOW.partition(":")
    if what in ("say-after", "score-after") and len(entered) == int(count):
        time.sleep(0.5)
        say(RULING if what == "say-after" else "info depth 1 score mate 0")


def lines():
    for line in iter(sys.stdin.readline, ""):
        line = line.rstrip("\n")
        yield line
        if HOW.startswith("on/"):
            _, word, text = HOW.split("/", 2)
            if line.split(" ")[0] == word:
                say(text)


def think(history, answer):
    """A ruling, and only then a move, which by then nobody wants."""
    if HOW not in ("think", "think-on") or "e2e4" not in history:
        return False
    say(RULING)
    if HOW == "think":
        time.sleep(1)
        say(answer + "a1a8")
    return True


def uci():
    history = ""
    for line in lines():
        if line == "uci":
            say("uciok")
        elif line == "isready":
            say("readyok")
        elif line.startswith("position") and HOW == "tell":
            say("info string got " + line)
        elif line.startswith("position"):
            history = line
        elif line == "stop" and HOW == "think-on":
            say("bestmove a1a8")
        elif line.startswith("go"):
            if HOW == "clock-only" and "wtime" not in line:
                continue  # as an engine that reads on until it gets a clock
            if think(history, "bestmove "):
                continue
            if not scripted() and not misbehave():
                say("info  depth 1\tscore cp 0")
                say("bestmove " + ("zz99" if HOW == "garbage" else reply()))
        elif line == "quit":
            return


def xboard(protocol):
    seconds, history = 0, ""
    for line in lines():
        word = line.split(" ")[0]
        if HOW == "late" and word in ("st", "usermove", "go"):
            # A result after the entered move, then a move after all of `st`.
            if word == "st":
                seconds = int(line.split()[1])
            elif word == "usermove":
                say(RULING)
            else:
                time.sleep(seconds)
                say("move " + reply())
            continue
        if word == "protover" and protocol == 2:
            say('feature myname="Fake" usermove=1 ping=1 time=0 done=1')
        elif word == "ping":
            say("pong " + line.split()[1])
        elif word == "go":
            if think(history, "move "):
                continue
            if not scripted() and not misbehave():
                if HOW == "garbage":
                    say("move zz99")
                elif HOW.startswith("score-after"):
                    say("move @@@@")
                elif protocol == 1:
                    say("1. ... " + reply())
                else:
                    say("move " + reply())
                    say("1/2-1/2 {after my move}")
        elif word == "usermove" or re.fullmatch("[a-h][1-8][a-h][1-8][qrbn]?", word):
            if HOW == "refuse":
                say("Illegal move: " + line.split()[-1])
            elif HOW == "tell":
                say("got " + line)
            history += line
            taken(line)
        elif word != "quit" and not HOW.startswith("on/"):
            say("Error (unknown command): " + word)
        if word == "quit":
            return


def start_board():
    board = {}
    for file, piece in zip("abcdefgh", "RNBQKBNR"):
        board[file + "1"], board[file + "2"] = piece, "P"
        board[file + "7"], board[file + "8"] = "p", piece.lower()
    return board


def move(board, text):
    piece = board.pop(text[0:2], None)
    if piece:
        board[text[2:4]] = {"6": "Q", "3": "N"}.get(text[4:], piece)


def set_up(board, placement):
    for row, rank in enumerate(placement.split("/")):
        file = 0
        for sign in rank:
            if sign.isdigit():
                file += int(sign)
            else:
                board["abcdefgh"[file] + str(8 - row)] = sign
                file += 1


def rows():
    """A board in eight lines, the last one left unfinished."""
    board = start_board()

    def show():
        say()
        printed = [
            "".join(board.get(f + str(r), ".") for f in "abcdefgh") + " "
            for r in range(8, 0, -1)
        ]
        say("\n".join(printed), end="")

    show()
    for line in lines():
        if line.startswith("fen "):
            board.clear()
            set_up(board, line.split()[1])
            show()
            continue
        if line:
            if HOW != "deaf":
                move(board, line)
            show()
            if HOW.startswith("say-after"):
                say()
                taken(line)
            continue
        elif misbehave():
            continue
        elif HOW == "half":
            say("\n" + "rnbqkbnr \n" * 3, end="")
            continue
        elif HOW == "garbage":
            board.pop("a8"), board.pop("b8"), board.pop("c8")
        elif HOW != "same":
            move(board, reply())
        show()


SPECIALS = {
    "short": ["a7a6", "a6a5", "a5a4", "h7h6"],
    "long": ["a7a6", "a6a5", "a5a4", "h7h6", "h6h5"],
    "passant": ["a7a6", "d7d5", "h7h6"],
}


def special(board, text):
    """A move with the second piece that castling or en passant takes along."""
    start, end = text[0:2], text[2:4]
    passed = board.get(start) == "P" and start[0] != end[0] and end not in board
    castles = {"e1g1": "h1f1", "e1c1": "a1d1"}.get(text) if board.get(start) == "K" else None
    move(board, text)
    if passed:
        board.pop(end[0] + start[1])
    if castles:
        move(board, castles)


def cells():
    """A board drawn with cursor positions, which replies by itself."""
    board = start_board()

    def show(missing=None, clear=False, twice=None):
        out = "\x1b[2J" if clear else "\x1b[0m"
        for row, rank in enumerate(range(8, 0, -1)):
            for column, file in enumerate("abcdefgh"):
                piece = board.get(file + str(rank), "\xa0" if HOW == "nbsp" else " ")
                color = "\x1b[48;5;94;37;1m" if (row + column) % 2 else ""
                if file + str(rank) != missing:
                    out += f"\x1b[{row + 2};{column * 2 + 3}H{color}{piece} "
            # A screen may arrive as one line for each rank.
            out += "\n" if HOW == "redrawn" and row < 7 else ""
        if twice:
            square, first, then = twice
            row, column = 8 - int(square[1]), ord(square[0]) - ord("a")
            for piece in (first, then):
                out += f"\x1b[{row + 2};{column * 2 + 3}H\x1b[0m{piece} "
        say(out + "\x1b[0m\x1b[11H")

    lines_in = lines()
    next(lines_in)
    show()
    for count, line in enumerate(lines_in):
        if line == "q":
            return
        if HOW == "ignore":
            show()
            continue
        # White castles or captures en passant, and one board shows that and
        # the answer. With "-only", the engine changes nothing of its own.
        if HOW.split("-only")[0] in SPECIALS:
            typed_move = line.replace(" ", "")
            special(board, typed_move)
            answers = SPECIALS[HOW.split("-only")[0]]
            last = count == len(answers) - 1
            if not (last and HOW.endswith("-only")):
                move(board, answers[count])
            show()
            continue
        move(board, line.replace(" ", ""))
        # One board only, with both moves.
        once = HOW in ("in-check", "takes-another", "moves-another")
        if HOW == "takes-another":
            board.pop("d7")  # as en passant takes a second piece
        if HOW == "moves-another":
            move(board, "h2h3")  # as castling moves a second piece
        if not once:
            show(missing="a8" if HOW == "redrawn" else None)
        if misbehave():
            continue
        time.sleep(0.05)
        # Screens that are drawn anew and leave a square out. "vanishes" draws
        # the new square of the piece twice, the blank last, and never draws its
        # old square. "wins" draws it twice with the piece last.
        if HOW in ("vanishes", "wins"):
            move(board, "e7e5")
            order = ("p", " ") if HOW == "vanishes" else (" ", "p")
            gone = "e7" if HOW == "vanishes" else "a5"
            show(missing=gone, clear=True, twice=("e5", *order))
            continue
        if HOW == "half":
            move(board, reply())
            show(missing="a8")
            continue
        if HOW == "garbage":
            board.pop("a8"), board.pop("b8"), board.pop("c8")
        elif HOW == "takes-another":
            move(board, "c7c6")
        else:
            move(board, reply())
        show(clear=HOW == "redrawn")


def spoken(text):
    return f"{text[:2]}-{text[2:]}".upper()


def typed(prompt="ready> "):
    """Prints its move as a sentence after a prompt without a newline."""
    say(prompt, end="")
    for line in lines():
        if line == "go":
            if not scripted() and not misbehave():
                say("My answer: " + ("zz99" if HOW == "garbage" else spoken(reply())))
        elif HOW == "refuse":
            say("What?")
        elif HOW == "tell":
            say("got " + line)
        else:
            taken(line)
        say(prompt, end="")


{
    "uci": uci,
    "xboard1": lambda: xboard(1),
    "xboard2": lambda: xboard(2),
    "rows": rows,
    "cells": cells,
    "typed": typed,
    "bare": lambda: typed(""),
}[KIND]()
