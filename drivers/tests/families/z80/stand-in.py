#!/usr/bin/env python3
"""Writes a ZX81 tape with a small Z80 program that knows no chess.

usage: python3 -I -B stand-in.py <ok|illegal|wrong-ruling|silence|crash|flood>

The program draws the start position, rank 1 at the top and the h file at the
left, waits for four keys and then does what the argument says. It is written
as machine code by hand, so that no assembler is needed.
"""

import sys

ORIGIN, BOARD, STRIDE = 0x4009, 0x433F, 11
MESSAGE, FLOOD = BOARD + 8 * STRIDE, 0x4100
KEYBOARD = 0x02BB


def code(letters):
    """ZX81 codes: capitals as they are, small letters inverse, '.' blank."""
    return [0 if c == "." else 38 + ord(c.upper()) - ord("A") + (128 if c.islower() else 0)
            for c in letters]


def square(name):
    """The address of a square such as e2."""
    return BOARD + (int(name[1]) - 1) * STRIDE + "hgfedcba".index(name[0])


def word(value):
    return [value & 255, value >> 8]


def move(text):
    """LD A,(from); LD (to),A; XOR A; LD (from),A."""
    source, target = square(text[:2]), square(text[2:])
    return [0x3A, *word(source), 0x32, *word(target), 0xAF, 0x32, *word(source)]


def copy(source, target, length):
    """LD HL,source; LD DE,target; LD BC,length; LDIR."""
    return [0x21, *word(source), 0x11, *word(target), 0x01, *word(length), 0xED, 0xB0]


def program(how):
    rows = ["RNBKQBNR", "PPPPPPPP", *["........"] * 4, "pppppppp", "rnbkqbnr", "XXXXXXXX"]
    data = 0x4200
    start = []
    for number, row in enumerate(rows):
        start += copy(data + 8 * number, BOARD + number * STRIDE, 8)
    # LD B,4; wait: PUSH BC; CALL KEYBOARD; POP BC; DJNZ wait.
    wait = [0x06, 0x04, 0xC5, 0xCD, *word(KEYBOARD), 0xC1, 0x10, 0xF9]
    loop = ORIGIN + len(start)
    answer = move("e2e4")
    if how == "ok":
        answer += move("e7e5")
    elif how == "illegal":
        answer += move("a1a8")
    elif how == "wrong-ruling":
        answer += move("e7e5") + copy(data + 72, MESSAGE, 8)
    elif how == "silence":
        answer = [0x18, 0xFE]  # JR $
    elif how == "crash":
        answer = [0xC3, *word(0x0100)]  # into the ROM, which is not there
    elif how == "flood":
        # Text that is no row of a board, over and over.
        answer = []
        for number in range(8):
            answer += copy(data + 64, BOARD + number * STRIDE, 8)
        answer += [0xC3, *word(FLOOD)]
    else:
        raise SystemExit("unknown behaviour: " + how)
    body = start + wait + answer + [0xC3, *word(loop)]
    assert ORIGIN + len(body) <= FLOOD
    body += [0] * (FLOOD - ORIGIN - len(body)) + [0xC3, *word(FLOOD)]
    body += [0] * (data - ORIGIN - len(body))
    body += [c for row in rows for c in code(row)] + code("RESIGNXX")
    return bytes(body)


if __name__ == "__main__":
    with open("stand-in.p", "wb") as tape:
        tape.write(program(sys.argv[1]))
