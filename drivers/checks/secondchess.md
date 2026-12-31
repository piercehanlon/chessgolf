# Safety record: SecondChess

Source key: `git:https://github.com/emdio/secondchess`
Saved copy: `github/emdio__secondchess-03c8514fa79f.tar.gz`
Commit: `03c8514fa79f923473150c51b82c9279692ceeb8`
SHA-256 of the saved copy: `00b0d182d0742415717d45a9614a4f8e87c075a168a9d4005d07d561790a8e01`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the file that the build command in `secondchess.engine` compiles. It was made by reading it.
Nothing from the archive was built or run before it was written.

## Files read

| File | SHA-256 |
| --- | --- |
| `secondchess.c` | `8120e446180ab2abd34ccc9a14f807efe0dd3b5293cd052482dd9d7fcbcf176c` |
| `Makefile` | `4590cf858290aea83f130a312eaff7989c6118e1b47c94ac03a5f34d94b6a860` |
| `README.txt` | `d6c76b4f59bfa27c508ccd84825f38d5ae43ddbfde39431e356294f6cce62515` |

In `secondchess.c` the start, the tables, the moving of pieces, the search and both command loops were read with the
comments left out. The move generation and the evaluation in the middle were only searched.

## Not read

`secondchess` and `secondchessW32.exe` are prebuilt programs and must not be run. The three pictures.

## What was found

- Build command: `gcc -O3 -funroll-loops -Wno-implicit-function-declaration -o chess secondchess.c`. Run command: `./chess`.
- Standard headers only. No file is opened, no program started, no network used and no environment variable read. No inline
  assembly and no code that runs during the build.
- It reads standard input and writes to standard output. The processor time is read with `clock`.
- Memory faults are possible: `scanf` reads words without a length, the game history is not checked, and with no legal
  move an unfilled move is played. These are faults, not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
