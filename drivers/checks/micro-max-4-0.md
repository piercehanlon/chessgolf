# Safety record: micro-Max 4.0

Source key: `https://home.hccnet.nl/h.g.muller/umax4_0.c`
Saved copy: `web/home.hccnet.nl/h.g.muller__umax4_0.c`
SHA-256 of the saved copy: `30b61c9aecedc3fac9d9d0858d1a99159ea56d4f9d2f558004a3bdb0e3350e6a`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the file that the build command in `micro-max-4-0.engine` compiles. It was made by reading it. Nothing
from the download was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `umax4_0.c` | `30b61c9aecedc3fac9d9d0858d1a99159ea56d4f9d2f558004a3bdb0e3350e6a` |

## Not read

The author's web page `max-src2.html` was read as text only for the account of the input form. No command uses it.

## What was found

- Build command: `gcc -O2 -std=gnu89 -o umax umax4_0.c`. Run command: `stdbuf -o0 ./umax`.
- The file includes no header. It calls only `rand`, `getchar` and `printf`.
- No file is opened, no program started, no network used and no environment variable read. No inline assembly and no code
  that runs during the build.
- The input line goes into nine numbers without a check, so a line longer than eight signs writes past them. The hash table
  takes about 200 MB. These are faults or limits of the program, not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
