# Safety record: Berserk

Source key: `git:https://github.com/jhonnold/berserk`
Saved copy: `github/jhonnold__berserk-d3467ac11166.tar.gz`
SHA-256 of the saved copy: `a814ab9d4a45ba2632c043d4a277c9a0b5ed7d49e2e2d2dddb7437b57864bc42`
This matches the checksum listed in `sources.json`.
Network file, saved apart:
`web/github.com/jhonnold__berserk-networks__releases__download__networks__berserk-a143ac0f6746.nn`, 45615904 bytes
SHA-256 of the network file: `a143ac0f674642841ce0fd735585f6b0545879a2bd93317f9436996eeb04214d`
This matches the checksum in `sources.json`. It is data that the program reads as numbers; its content was not examined.
Date: 2026-12-30

This record covers the files that the build command in `berserk.engine` compiles or includes. It was made by reading and
searching them. Nothing from the archive was built or run before it was written.

## Files read

| File | SHA-256 | Part read |
| --- | --- | --- |
| `src/makefile` | `1888c190118bba413b2c9821397b02b2002dcbb50f4407e8b2829517f0e082b0` | completely |
| `src/berserk.c` | `cf7bee3764304ffdf58a15e41e55b927c7267936e4e7606fbec055090e932133` | completely |
| `src/datagen.c` | `b3328ebb71d362d2b4552138f1844206c8823f3384cf33dd0fed935964bd862b` | the reading of the opening file |
| `src/nn/evaluate.c` | `cea2188db5c68cfe22b9bbef8a07b24cb9a9870e30e11d994c5411a6c36ea726` | how the network is included |

All compiled files and their headers were also searched for file access, program starts, network calls, environment
variables, signals, inline assembly and constructors. The move generation, the search, the evaluation and the other code
were not read line by line.

## Not read

`resources/`, `tests/`, `docs/`, `.github/` and `.claude/` of the download. The build does not use them, and nothing in
them was run or followed.

## What was found

- Build: one `gcc` command. No script of the download runs; the makefile, which downloads a network, is not used.
  `incbin.h` makes the assembler put the network file into the program.
- No network use, no program started, no environment variable read.
- Files are opened only on request: the argument `genfens`, which the run line does not give, or the options `EvalFile`
  and `SyzygyPath`, which the driver does not send.
- It asks the system for large pages for its table (`madvise`).

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folder.
- Running out of memory or processor time: keep the memory, process and time limits.

Result: may run
