# Safety record: mcu-max 2.0.0

Source key: `git:https://github.com/Gissio/mcu-max`
Saved copy: `github/Gissio__mcu-max-a6da8c2e3f26.tar.gz`
Commit: `a6da8c2e3f26007477088e2a4560825780914983`
SHA-256 of the saved copy: `20101ebd762f33a345de399fa241b80b1c7a97d603438a18a81ad009e4bbb2a7`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build command in `mcu-max-2-0-0.engine` compiles. It was made by reading them.
Nothing from the archive was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `src/mcu-max.c` | `babd6d15a31ab86f7e3066fefdaf43e92ffc41c4fc56416a6c96934f1c48e9f4` |
| `src/mcu-max.h` | `f4582f17f506aca98bca87c248fd77c883ab6ab067082d533dc757fa71930043` |
| `examples/mcu-max-uci/main.c` | `c6951fcb108e5d5aa52580270d0d466eb4303b531012b9bac32a32fb636c5d8a` |
| `examples/mcu-max-uci/CMakeLists.txt` | `33eb26654210ffd249f2e879bf25b47e61336ff9df957e409f2c867168ac0065` |

Comments of `src/mcu-max.c` were not read. `src/mcu-max.h` was searched for includes and read in part.

## Not read

`tests/`, `examples/arduino/`, `docs/`, `.github/` and the project files at the top, except parts of `README.md`. No
command uses them. The tests hold Python programs that start other programs.

## What was found

- Build command: `gcc -O2 -std=gnu99 -Isrc -o mcu examples/mcu-max-uci/main.c src/mcu-max.c`. Run command: `./mcu`.
- Standard headers only. No file is opened, no program started, no network used and no environment variable read. No inline
  assembly and no code that runs during the build.
- It reads commands from standard input and writes to standard output. The processor time is read with `clock`.
- A FEN with many spaces or parts is cut to the size of its buffer. A depth given to `go` is held between 1 and 90.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
