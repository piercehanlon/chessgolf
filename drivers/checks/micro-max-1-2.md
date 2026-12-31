# Safety record: micro-Max 1.2

Source key: `https://home.hccnet.nl/h.g.muller/max1.html`
Saved copy: `web/home.hccnet.nl/h.g.muller__max1.html`
SHA-256 of the saved copy: `cd0605646aab34ac3aed8bc4ebade966a2f018de9eaf355c0f4c6a510044e8a4`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the text of the one `<pre>` block of the page, which the build command in `micro-max-1-2.engine`
compiles. It was made by reading it. Nothing from the download was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `max1.html`, its `<pre>` block | `cd0605646aab34ac3aed8bc4ebade966a2f018de9eaf355c0f4c6a510044e8a4` |

## Not read

The rest of the page is not used by any command. No script of the page is run.

## What was found

- Build command: `gcc -O2 -std=gnu89 -o umax umax1_2.c`. Run command: `stdbuf -o0 ./umax`.
- The text includes no header. It calls only `getchar` and `printf`.
- No file is opened, no program started, no network used and no environment variable read. No inline assembly and no code
  that runs during the build.
- The input line goes into nine numbers without a check, so a longer line writes past them. This is a fault of the
  program, not hidden behavior.
- Nothing in the text reads as instructions to the reader.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
