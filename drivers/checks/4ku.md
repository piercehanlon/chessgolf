# Safety record: 4ku

Source key: `git:https://github.com/kz04px/4ku`
Saved copy: `github/kz04px__4ku-917a08741cef.tar.gz`
SHA-256 of the saved copy: `f2ab19f5f0646fde5cf94163d73541d41c730b6477f8b53427d8a33efd4a66d8`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

This record covers only the file that the build command in `4ku.engine` compiles. It was made by reading it. Nothing from
the archive was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `src/main.cpp` | `d844629ab41a4ee1a09844ccb4b279e295ab88a851a2defc16a3f37c321c3867` |
| `Makefile` | `69bc84f4c126b6c00cebce99abf5466ece936db4841654bbed2816373ea81b18` |
| `CMakeLists.txt` | `d5cb08c7349fb1a3643632e077be14056234e3620388be8d3ac878d13074fdff` |
| `src/CMakeLists.txt` | `3cac5b9c6269052787a4302a91b3ff06693c95e0724ee9a4d9d7ddd53ef30437` |
| `src/launcher.sh` | `138466761855bf5d53a78e7f986f6d6ec3851521ef2e263bf5154441c2d956f9` |
| `build-mini.sh` | `65abd6cf036d0e8c6fa993a5315f47d9bced494622b7eb3f92e0abd965622b07` |
| `README.md` | `29e98d1bae83facf4bb83d5ef07762c9f9f0fd2ed2c4b819927fd543f547cced` |

In `src/main.cpp`, comment-only and empty lines were not read.

## Not read

`minifier/minify.py`, `LICENSE`, `.clang-format` and `.gitignore`. No command uses them. `build-mini.sh` and
`src/launcher.sh` are not used either: the launcher unpacks a compressed source into a temporary file and runs it.

## What was found

- Build command: `g++ -std=c++17 -O3 -march=x86-64-v3 -pthread -DNDEBUG -o engine src/main.cpp`. Run command: `./engine`.
- Standard headers only. No file is opened, no program started, no network used and no environment variable read. No inline
  assembly and no code that runs during the build.
- It reads commands from standard input and writes to standard output. The clock is read with `clock_gettime`.
- `go` waits for the word `wtime` (or `btime` for Black) and reads on through later lines until it sees it, so a `go` without
  it gets no answer.
- Memory faults are possible: move lists hold 256 moves and are not checked, and a malformed position can index past a table.
  These are faults, not hidden behaviour.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
