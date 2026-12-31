# Safety record: micro-Max 3.2

Source key: `https://home.hccnet.nl/h.g.muller/umax3_2.c`
Saved copy: `web/home.hccnet.nl/h.g.muller__umax3_2.c`
SHA-256 of the saved copy: `98f499c1630ba578b99b88eb9d4e57178e4989a78f441d9db107346afab64678`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the file that the build command in `micro-max-3-2.engine` compiles. It was made by reading it. Nothing
from the download was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `umax3_2.c` | `98f499c1630ba578b99b88eb9d4e57178e4989a78f441d9db107346afab64678` |

## Not read

The author's web page `max-src2.html` is not used by any command.

## What was found

- Build command: `gcc -O2 -std=gnu89 -o umax umax3_2.c`. Run command: `stdbuf -o0 ./umax`.
- The file includes no header. It calls only `rand`, `getchar` and `printf`.
- No file is opened, no program started, no network used and no environment variable read. No inline assembly and no code
  that runs during the build.
- The input line goes into nine numbers without a check, so a longer line writes past them. The hash table takes about
  200 MB. These are faults or limits of the program, not hidden behavior.
- Nothing in the file reads as instructions to the reader.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
