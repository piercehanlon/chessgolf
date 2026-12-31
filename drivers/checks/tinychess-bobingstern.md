# Safety record: TinyChess (Bobingstern)

Source key: `git:https://github.com/Bobingstern/TinyChess`
Saved copy: `github/Bobingstern__TinyChess-a0282dc4e80a.tar.gz`
SHA-256 of the saved copy: `9830ffaefa944d9885879aa18c437dca570de1fa08281b21118776e1dc8a6116`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

The check was made by reading and searching. Nothing from the download was built or run before it was written.

## Files read

`src/main.cpp`, `src/engine/engine.cpp`, `src/engine/engine.h`, `src/engine/search.cpp`, the reading and printing of moves
in `src/board/utils.cpp`, `CMakeLists.txt` and `README.md`. All files under `src` were searched for includes and for calls
that open files, start programs or threads, use the network, read the environment or hold assembly.

## Not read

The rest of the move generator and the evaluation was not read line by line. `CMakeLists.txt` is not used by the build.

## What was found

- Build command: `g++` compiles the C++ files under `src` to `engine`. Run command: `./engine`.
- It includes only standard headers and its own. It reads standard input and writes standard output.
- No file is opened, no program started, no network used, no environment variable read, no inline assembly found, and no
  code runs during the build.
- Nothing seen reads as instructions to the reader.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
