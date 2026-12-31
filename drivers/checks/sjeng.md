# Safety record: Sjeng 11.2

Source key: `https://deb.debian.org/debian/pool/main/s/sjeng/sjeng_11.2.orig.tar.gz`
Saved copy: `web/deb.debian.org/debian__pool__main__s__sjeng__sjeng_11.2.orig.tar.gz`
SHA-256 of the saved copy: `b4538d225bdcacd788df4be00f585d279e51ae899974be23baff44f385b151de`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

The check was made by reading and searching. Nothing from the download was built or run before it was written.

The build also uses the header `gdbm.h` of the system's GNU database library, taken from the Ubuntu package
`libgdbm-dev` 1.26-1build1, and links the installed `libgdbm.so.6`. Neither is part of the download.

## Files read

`sjeng.h`, `configure.in`, `config.h.in`, `Makefile.am`, `sjeng.rc`, the program start and command loop in `sjeng.c`,
`rcfile.c`, the start of the endgame tables in `segtb.c`, and in `utils.c` the parts that read input, poll it and write a
file. All C files and headers were searched for calls that open, remove or rename files, start programs, use the network,
read the environment or hold assembly.

## Not read

The rest of the C files was not read line by line. `configure`, `Makefile.in` and the other build scripts are not used.

## What was found

- Build command: an empty `config.h` is made, then GCC compiles the C files of `Makefile.am` and links gdbm. Run command: `./engine`.
- It opens fixed names in its own folder: `sjeng.rc`, opening books (`*.opn`), learn files (`*.lrn`, which it creates) and
  endgame tables. Its commands `test`, `book` and `perft` open a file that the typed text names; we never type them.
- `select` on standard input is used to notice a command during a search. A signal setting ignores Ctrl-C.
- No program is started, no network used, no environment variable read, no inline assembly found, and no code runs during
  the build.
- Nothing seen reads as instructions to the reader.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
