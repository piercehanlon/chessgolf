# Safety record: OliThink 5

Source key: `git:https://github.com/olithink/OliThink`
Saved copy: `github/olithink__OliThink-3867376d8d28.tar.gz`
Commit: `3867376d8d28a3d79607e2e3ec66dcfff48d0263`
SHA-256 of the saved copy: `13beb5986a50d42e6b7286808d2d1991c94bc7a7fcc0c70e4b6b3fe6340d8446`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the file that the build command in `olithink-5.engine` compiles. It was made by reading it.
Nothing from the archive was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `src/olithink.c` | `43eeca1e6d0655f2368dcd457b845e54eace888bbb4195f66ca22871a28febe3` |
| `src/Makefile` | `c355f4ee4eb5975832d6fa1bc7d6b0a3b25b222e4d64d96c33daa57ff7e65c61` |

## Not read

The programs in `bin/` are prebuilt. No command uses them, and they must not be run. The other text files were not read
beyond a search and parts of them.

## What was found

- Build command: `clang -O3 -march=x86-64-v3 -o olithink src/olithink.c`. Run command: `./olithink`.
- Standard headers and, on Linux, `sys/time.h`. The parts for Windows are not compiled. No file is opened, no program
  started, no network used and no environment variable read. No inline assembly and no code that runs during the build.
- It reads standard input, looks with `select` whether input is waiting while it searches, and writes to standard output.
  The clock is read with `gettimeofday`.
- Memory faults are possible: a FEN is read into fixed buffers without a check, and the game history holds 1024 half-moves.
  These are faults, not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
