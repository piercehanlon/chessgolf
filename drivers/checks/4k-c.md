# Safety record: 4k.c

Source key: `git:https://github.com/GediminasMasaitis/4k-dot-c`
Saved copy: `github/GediminasMasaitis__4k-dot-c-4c8abe5b9b9f.tar.gz`
Commit: `4c8abe5b9b9f5fc29835ec1bb6724cb4c3b3e709`
SHA-256 of the saved copy: `f2d5720da3b3ace936028d08ce534d9e96d2eeae88b95fb7fe048eb23620b82a`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the file that the build command in `4k-c.engine` compiles. It was made by reading it. Nothing from
the archive was built or run before it was written.

## Files read

| File | SHA-256 |
| --- | --- |
| `4k.c` | `7031e8909e256140bee03f87bae9b04cc6dc9bef61d3ffebfc09131568a739a3` |
| `Makefile` | `1e328630dc5f0ecb84be9c828c249257512a15d8de26c18d8178b50f1bae4dc7` |

In `4k.c` the input and output, the part for builds without the C library, the threads, the commands and `main` were read,
and the whole file was searched for inline assembly, file access, program starts and network calls. The move generation,
the evaluation and the search were not read line by line.

## Not read

The compressor, the loader, the linker scripts and the Python scripts. The build command uses none of them.

## What was found

- Build command: `gcc -std=gnu2x -Wno-deprecated-declarations -Wno-format -march=x86-64-v3 -static -O3 -pthread -DFULL
  -DNDEBUG -o 4kc 4k.c`. Run command: `./4kc`.
- Standard headers only in this build. All inline assembly with system calls stands in parts that are compiled only without
  the C library. No file is opened, no program started, no network used and no environment variable read. No code runs
  during the build.
- It reads standard input a word at a time, writes to standard output and reads the clock. It starts more threads only when
  asked with `setoption`.
- A line is read into 4096 bytes and words are not checked for length. This is a fault, not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
