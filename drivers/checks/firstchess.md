# Safety record: FirstChess

Source key: `http://devwebcl.atarionline.pl/cc65/firstchess.c`
Saved copy: `web/devwebcl.atarionline.pl/cc65__firstchess.c`
SHA-256 of the saved copy: `dac95a321a41ad86d6d74dab5d5105d39192b9c9468e9a1302b8b1ce58fbb491`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the file that the build command in `firstchess.engine` compiles. It was made by reading it. Nothing
from the download was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `firstchess.c` | `dac95a321a41ad86d6d74dab5d5105d39192b9c9468e9a1302b8b1ce58fbb491` |

## Not read

The page of the site, `cc65`, is not used by any command.

## What was found

- Build command: an empty file `conio.h` is made, then `gcc -O2 -std=gnu89 -I. -o engine firstchess.c`. Run command:
  `stdbuf -o0 ./engine`.
- It includes `stdio.h`, `string.h`, `conio.h` and `assert.h`. It calls `printf`, `puts`, `fgets`, `sscanf`, `strcmp` and
  `assert`. It uses nothing from `conio.h`: the only such call is inside a comment.
- No file is opened, no program started, no network used and no environment variable read. No inline assembly and no code
  that runs during the build.
- Squares are held in unsigned numbers and compared with zero, so the move generator can read and write outside the board.
  The history has room for 60 moves. These are faults of the program, not hidden behavior.
- Nothing in the file reads as instructions to the reader.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
