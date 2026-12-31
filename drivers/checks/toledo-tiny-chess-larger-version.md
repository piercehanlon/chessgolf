# Safety record: Toledo Tiny Chess, larger version

Source key: `https://nanochess.org/archive/tiny_chess_2.html`
Saved copy: `web/nanochess.org/archive__tiny_chess_2.html`
SHA-256 of the saved copy: `0236372a80f71293335f4151c5190deda7dc9d26d2df461685867613e36e56dd`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the commands in `toledo-tiny-chess-larger-version.engine` use. It was made by reading them. Nothing from the download was run before this record was written.

## Files

| File | SHA-256 |
| --- | --- |
| `index.html (the saved page)` | `0236372a80f71293335f4151c5190deda7dc9d26d2df461685867613e36e56dd` |

## What was found

- One page of 1.4 kB with one script, read completely. It loads no other file.
- One `setTimeout` is given fixed text of the script itself, which the browser runs as code.
- No network calls of its own, no storage, no `eval` and no `Function` built from text.
- Nothing is built.

## What the sealed setup still has to prevent

- Any network use. The sandbox has no network.
- Reading or writing outside the run folder.
- Running out of memory or processor time: keep the limits on time, memory and processes.

Result: may run
