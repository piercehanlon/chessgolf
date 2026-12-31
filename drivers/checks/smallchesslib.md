# Safety record: smallchesslib

Source key: `git:https://gitlab.com/drummyfish/smallchesslib`
Saved copy: `gitlab/drummyfish__smallchesslib-aa7911f532c3.tar.gz`
Commit: `aa7911f532c34b5b37a9e8f58a32ea17d2f6aa72`
SHA-256 of the saved copy: `faa244255d76544cd9c4ff2d070e913b89322921f6861e43bbd4738ce46b1bcc`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build command in `smallchesslib.engine` compiles. It was made by reading them.
Nothing from the archive was built or run before it was written.

## Files read

| File | SHA-256 |
| --- | --- |
| `smolchess.c` | `0105ab52d82b3ff1a5bacd36c726600435b9046c7afa9d870fa08aeda430177f` |
| `smallchesslib.h` | `5992d1eeb15b71329b325acfc7218269d0a5708dc7460cec01fe45e475c38f8b` |

`smolchess.c` was read completely. `smallchesslib.h` was searched for includes, file access, program starts, network
calls and inline assembly, and the reading of a move was read. The rest of the library was not read line by line.

## Not read

`test.c`, `testSpeed.c`, `convertPieces.c`, the scripts in `tools/`, the picture and the license. No command uses them.

## What was found

- Build command: `gcc -O3 -std=gnu99 -Wno-incompatible-pointer-types -o smolchess smolchess.c`. Run command: `./smolchess -x`.
- The program includes `stdio.h` and `time.h`, the library only `stdint.h`. No program is started, no network used, no
  environment variable read, and there is no inline assembly and no code that runs during the build.
- The program opens a file only with the option `-d`, which writes `board.ppm`, or when it was built with a debug switch,
  which is off. The run command does neither.
- `gets` reads into a buffer of 256 bytes without a check. This is a fault, not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
