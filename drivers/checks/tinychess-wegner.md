# Safety record: tinychess (Wegner)

Source key: `git:https://github.com/zwegner/tinychess`
Saved copy: `github/zwegner__tinychess-5a3395a293f5.tar.gz`
SHA-256 of the saved copy: `8a1ab585c0e7ca0b19088eb45805dbc28f6b100a9cd44aecbec2137f1e99fb9a`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

The check was made by reading. Nothing from the download was built or run before it was written.

## Files read completely

Both files of the archive: `tinychess.c` and `README.md`.

## Not read

Nothing.

## What was found

- Build command: `gcc -O2 -std=gnu89 -o engine tinychess.c`. Run command: `./engine`.
- The file includes no header. It calls only `read` on standard input, `write` on standard output and `exit`.
- No file is opened, no program started, no network used and no environment variable read. No inline assembly and no code
  that runs during the build.
- The history of made moves has room for 99 entries (`K[99]`), so a long game writes past it. The board signs and the moves
  are read into nine bytes (`read(0,t,9)`). The first is a fault of the program, not hidden behavior.
- Nothing in the files reads as instructions to the reader.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
