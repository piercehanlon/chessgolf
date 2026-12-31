# Safety record: GreKo 12.5

Source key: `https://sourceforge.net/projects/greko/files/greko-12.5.zip/download`
Saved copy: `web/sourceforge.net/projects__greko__files__greko-12.5.zip__download`
SHA-256 of the saved copy: `95b9a710be7537ea48cda8783c1f4f908abe10bb5230e510e489105859a5351a`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

The check was made by reading and searching. Nothing from the download was built or run before it was written.

## Files read

`src/main.cpp`, `src/unix.cpp`, `src/config.h`, `src/defaults.h`, `src/Makefile.linux` and the loading of the opening book
in `src/book.cpp`. All files under `src` were searched for includes and for calls that open, remove or rename files, start
programs or threads, use the network, read the environment or hold assembly.

## Not read

The move generator, the search and the evaluation were not read line by line. The Windows program, `win32.cpp` and the
project files of a Windows compiler are not used.

## What was found

- Build command: `g++` compiles the C++ files of `Makefile.linux` to `engine`. Run command: `./engine`.
- It reads `GreKo.ini`, `book.bin` and `book.txt` if they are in its folder, and writes `greko.log` only if `GreKo.ini`
  asks for it. None of these files is put into the folder. Its commands `load`, `mt`, `epdtest` and `book` open a file that
  the typed text names; we never type them.
- `select` on standard input is used to notice a command during a search. A signal setting ignores Ctrl-C.
- No program is started, no network used, no environment variable read, no inline assembly found, and no code runs during
  the build.
- Nothing seen reads as instructions to the reader.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
