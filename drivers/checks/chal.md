# Safety record: Chal

Source key: `git:https://github.com/nogiator/c_chess_engine`
Saved copy: `github/nogiator__c_chess_engine-27830b392ddf.tar.gz`
Commit: `27830b392ddfebb809389512b449e50341064823`
SHA-256 of the saved copy: `9c0ccf393cb6df2b8eb859a2866c8d36601111972a07d6ce4de1ce99262fb178`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the file that the build command in `chal.engine` compiles. It was made by reading it. Nothing from
the archive was built or run before it was written.

## Files read

| File | SHA-256 |
| --- | --- |
| `src/chal.c` | `f1729be73d807116a99419f2269e9f71f394402e314072b8ba99d189928f93f4` |
| `Makefile` | `393bb7157fe3404065b845106beb167d4b6f49b70cca375b299187ab5a52b584` |

In `src/chal.c` the reading of commands, the root of the search and the parts that print were read. The whole file was
searched for includes, file access, program starts, network calls, environment variables and inline assembly. The move
generation, the evaluation and most of the search were not read line by line.

## Not read

`.gitignore`, `LICENSE` and `bin/.gitkeep`. `README.md` was read in part.

## What was found

- Build command: `gcc -O2 -std=gnu99 -o chal src/chal.c -lm`. Run command: `./chal`.
- Standard headers only. No file is opened, no program started, no network used and no environment variable read. No inline
  assembly and no code that runs during the build.
- It reads commands from standard input and writes to standard output. The processor time is read with `clock`.
- `setoption name Hash` can ask for up to any amount of memory. The driver does not send it.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
