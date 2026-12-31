# Safety record: MSCP

Source key: `git:https://github.com/Tronix286/mscp`
Saved copy: `github/Tronix286__mscp-e50bbb5f3e86.tar.gz`
Commit: `e50bbb5f3e869b7e464ec4835433b9696dedd0e0`
SHA-256 of the saved copy: `cd8732cad264e9b9e8f627862b2d4c1815117b891735dd8af5ce28cdaba4f997`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the commands in `mscp.engine` use. It was made by reading them. Nothing from the
archive was built or run before it was written.

## Files read

| File | SHA-256 |
| --- | --- |
| `Original/mscp_orig.c` | `51f1cae79b72392007a43cf5df00842b5093166fb76b436b129e0da340195e28` |
| `Original/Makefile` | `f61dc5f521859a33e2d45341d27cadac8e81ff2bf04c9bee17e45de71593d4ff` |

In `Original/mscp_orig.c` the reading of commands, the move input, the book, the root of the search, the commands and
`main` were read. The whole file was searched for includes, file access, program starts, network calls, environment
variables and inline assembly. The move generation, the evaluation and the rest of the search were not read line by line.

## Not read

The programs `MSCP.COM`, `Original/mscp.exe` and `Original/dumpbook.exe` must not be run. The books, the port's `mscp.c`
(searched only), `Original/mscp.c` (compared with `mscp_orig.c` in part), the batch file and the text files other than the
two `README` files.

## What was found

- Build command: `gcc -Wall -O2 -std=c89 -pedantic -o mscp Original/mscp_orig.c`. Run command:
  `sh -c ': > book.txt; exec ./mscp'`.
- Standard headers only. The one file it opens is `book.txt` in the working folder, for reading. It writes none. No program
  started, no network used, no environment variable read, no inline assembly and no code that runs during the build.
- It handles the interrupt signal and reads the clock only to seed its random numbers.
- A very long game runs past fixed tables; it ends a game itself after 1000 half-moves.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
