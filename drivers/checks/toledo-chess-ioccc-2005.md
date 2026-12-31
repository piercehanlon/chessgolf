# Safety record: Toledo chess (IOCCC 2005)

Source key: `https://www.ioccc.org/2005/toledo/toledo.c`
Saved copy: `web/www.ioccc.org/2005__toledo__toledo.c`
SHA-256 of the saved copy: `f18bcf52fc30a105aa3b25a6523129f3963a92bbc99142f69c47732640956069`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the file that the build command in `toledo-chess-ioccc-2005.engine` compiles. It was made by reading
it. Nothing from the download was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `toledo.c` | `f18bcf52fc30a105aa3b25a6523129f3963a92bbc99142f69c47732640956069` |

## Not read

The other saved files, `toledo.orig.c` and the contest page `index.html`, are not used by any command. The page was read as
text only for how the program is used.

## What was found

- Build command: `gcc -O2 -std=gnu89 -o toledo toledo.c`. Run command: `stdbuf -o0 ./toledo a`.
- It includes only `setjmp.h`. It calls `getchar`, `puts`, `putchar`, `printf`, `rand`, `setjmp` and `longjmp`.
- No file is opened, no program started, no network used and no environment variable read. No inline assembly and no code
  that runs during the build.
- At the end of its input it keeps reading without stopping, so the time limit of the sandbox has to end it.
- Nothing in the file reads as instructions to the reader.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
