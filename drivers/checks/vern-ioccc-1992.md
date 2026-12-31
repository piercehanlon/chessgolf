# Safety record: vern (IOCCC 1992)

Source key: `https://www.ioccc.org/1992/vern/vern.c`
Saved copy: `web/www.ioccc.org/1992__vern__vern.c`
SHA-256 of the saved copy: `cd220410c81a547640ce3ddbfefc33c036b77009eeedd068d9c41b70e0c00b66`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the file that the build commands in `vern-ioccc-1992.engine` use. The commands are those of the
contest's `Makefile` (SHA-256 `04ff2147790eb3f1339655420bcfe4ea8e166850ae485135bdd7000eb80601c7`, saved beside the source),
which was read and is not run. It was made by reading it. Nothing
from the download was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `vern.c` | `cd220410c81a547640ce3ddbfefc33c036b77009eeedd068d9c41b70e0c00b66` |

## Not read

The contest page `index.html` is not used by any command. It was read as text only for the form of the moves. The files
`var.mk` and `1337.mk` that the `Makefile` includes are not part of the saved copy and are not used.

## What was found

- Build commands: the two `sed` calls of the `Makefile`, which write `vern.tmp.c` from `vern.c`, then
  `cc -std=gnu90 -O3 vern.tmp.c -o vern`. The substitutions only turn pairs of signs into C text, such as `#define `.
- Run command: `sed` turns each typed move into the program's numbers and feeds `./vern`.
- The source includes only `stdio.h`. It calls `printf`, `scanf`, `putchar`, `fflush`, `write` on standard output, `rand`,
  `srand`, `time`, `strtol` and `atoi`.
- No file is opened, no program started, no network used and no environment variable read. No inline assembly and no code
  that runs during the build.
- At the end of its input it keeps reading without stopping, so the time limit of the sandbox has to end it.
- Nothing in the file reads as instructions to the reader.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
