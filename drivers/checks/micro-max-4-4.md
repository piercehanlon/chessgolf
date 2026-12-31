# Safety record: micro-Max 4.4

Source key: `https://home.hccnet.nl/h.g.muller/umax4_4.c`
Saved copy: `web/home.hccnet.nl/h.g.muller__umax4_4.c`
SHA-256 of the saved copy: `6b01369d3dac69840ba42fb85aa38491db0221e764779c9893c400ce02772808`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the file that the build command in `micro-max-4-4.engine` compiles. It was made by reading it. Nothing
from the download was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `umax4_4.c` | `6b01369d3dac69840ba42fb85aa38491db0221e764779c9893c400ce02772808` |

## Not read

The author's web page `max-src2.html` was read as text only for the account of the input form. No command uses it.

## What was found

- Build command: `gcc -O2 -std=gnu89 -o umax umax4_4.c`. Run command: `stdbuf -o0 ./umax`.
- The file includes no header. It calls only `rand`, `getchar` and `printf`.
- No file is opened, no program started, no network used and no environment variable read. No inline assembly and no code
  that runs during the build.
- The input line goes into nine numbers without a check, so a line longer than eight signs writes past them. The hash table
  takes about 200 MB. These are faults or limits of the program, not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
