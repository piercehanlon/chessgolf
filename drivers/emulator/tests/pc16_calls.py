#!/usr/bin/env python3
"""Tests the DOS and BIOS calls of pc16.py with small programs written here.

usage: python3 -B tests/pc16_calls.py pc16.py    (Unicorn on the path)
"""

import subprocess
import sys
import tempfile
from pathlib import Path


def run(program, lines, *settings):
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "program.com"
        path.write_bytes(bytes.fromhex(program))
        done = subprocess.run(
            [sys.executable, "-B", sys.argv[1], f"file={path}", "mode=com", *settings],
            input=lines, capture_output=True, timeout=60)
    assert done.returncode == 0, done
    return done.stdout


WAIT = b"emulator: waiting for a key\n"

# Read a key with echo (int 21h AH=01h); write it again, a zero byte, CR and two
# LF (int 29h); wait for a key.
CHARACTERS = "b401cd21 cd29 b000cd29 b00dcd29 b00acd29 cd29 b400cd16 cd20"
assert run(CHARACTERS, b"a\n", "zero=.", "compact=1") == WAIT + b"aa.\n" + WAIT
assert run(CHARACTERS, b"a\n") == WAIT + b"aa\0\r\n\n" + WAIT

# 40 columns; write "A" and a zero byte at rows 1 and 2 of the text screen, then
# wait for a key: the 8 by 8 places from row 1 are printed.
SCREEN = "b80000cd10 b800b88ec0 bf5000 b84107ab bfa000 b80007ab b400cd16 cd20"
EMPTY = b"........\n"
assert run(SCREEN, b"", "board=1,0") == b"A.......\n" + EMPTY * 7 + WAIT

# Put the cursor at row 0, column 0; write the scan code of every key.
CURSOR = "31d2 b402 cd10 b400cd16 88e0 cd29 ebf6"
BOARD = (EMPTY * 8) + WAIT
ARROWS = ("board=0,0", "cursor=1")
assert run(CURSOR, b"b8a7\n", *ARROWS) == BOARD + b"\x4d\x1c\x50\x4b\x1c\n" + BOARD
assert run(CURSOR, b"go\n", *ARROWS) == BOARD + b"\x1c\x1c\n" + BOARD
# A board with White at the top: h1 is the upper left square.
TURNED = (*ARROWS, "files=hgfedcba", "ranks=12345678")
assert run(CURSOR, b"g1h2\n", *TURNED) == BOARD + b"\x4d\x1c\x50\x4b\x1c\n" + BOARD
assert b"cannot type: z9z9" in run(CURSOR, b"z9z9\n", *ARROWS)

# Echo four keys, then answer "h2h3".
ANSWER = ("b90400 b400cd16 cd29 e2f8"
          " b068cd29 b032cd29 b068cd29 b033cd29 ebe3")
assert run(ANSWER, b"e2e4\n", "answer=1", "mirror=1") == (
    WAIT + b"e7e5h2h3\nmove h7h6\n" + WAIT)

# Take a key and write nothing: the next wait says so.
SILENT = "b400cd16 ebfa"
assert run(SILENT, b"a\n", "answer=1") == WAIT + b"emulator: nothing written\n" + WAIT

# Write "A", a tab, "B" and a line end up to the "$" (int 21h AH=09h).
STRING = "b409 ba0d01 cd21 b400cd16 cd20 4109420d0a24"
assert run(STRING, b"") == b"A       B\r\n" + WAIT

print("ok")
