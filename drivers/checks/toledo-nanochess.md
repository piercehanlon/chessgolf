# Safety record: Toledo Nanochess

Source key: `https://nanochess.org/toledo_nanochess.c`
Saved copy: `web/nanochess.org/toledo_nanochess.c`
SHA-256 of the saved copy: `9dce600ae23e06042a14c915bb29a9516a6304c0070db4e13eecde8cb6a23540`
This matches the checksum listed in `sources.json`.
Date: 2026-12-28

This record covers only the files that the commands in `toledo-nanochess.engine` use. It was made by reading them. Nothing from the archive was built or run.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `toledo_nanochess.c` | `9dce600ae23e06042a14c915bb29a9516a6304c0070db4e13eecde8cb6a23540` |

## Only searched

Nothing. The saved copy is this one file.

## What was found

- Build command: `gcc -O2 -std=gnu89 -o toledo toledo_nanochess.c`. Run command: `stdbuf -o0 ./toledo`.
- The code is deliberately tiny and hard to read. The whole file was read. It has no `#include`, no inline assembly, no unusual bytes and no encoded program.
- It calls two library functions only. `getchar` (the macro `F` on line 12) reads one character from standard input. `putchar` (line 29) writes one character of the board to standard output. The other names followed by brackets are the program's own search function `X` (lines 17 to 28) and `main`.
- The strings on lines 10 and 11 are tables of piece values, directions and piece letters. The string on line 19 is a list of directions used by position. None is run as code.
- No network use, no files, no other programs, no environment variables.
- Line 30: typed coordinates are not checked, so unexpected input reads or writes outside the board array.
- Line 30: when input ends, the loop waiting for the end of the line never finishes, so the program keeps using a processor until it is stopped. This was found by reading and has not been run.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on after its input closes: the time limit and the end of the sandbox must stop it.
- A crash from bad input: keep the engine inside the sandbox.

Result: may run
