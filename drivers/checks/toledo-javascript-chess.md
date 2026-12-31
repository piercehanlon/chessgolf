# Safety record: Toledo Javascript Chess

Source key: `https://nanochess.org/toledo_javascript_chess_1.html`
Saved copy: `web/nanochess.org/toledo_javascript_chess_1.html`
SHA-256 of the saved copy: `0e19bda5b855bf7c37dcf18cc7dc6969ff9ce126e68456449c01d5627351ebf8`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the commands in `toledo-javascript-chess.engine` use. It was made by reading them. Nothing from the download was run before this record was written.

## Files

| File | SHA-256 |
| --- | --- |
| `index.html (the saved page)` | `0e19bda5b855bf7c37dcf18cc7dc6969ff9ce126e68456449c01d5627351ebf8` |

## What was found

- One page of 2.2 kB with one script, read completely. It loads no other file.
- One `setTimeout` is given fixed text of the script itself, which the browser runs as code. `document.write` writes its own table.
- No network calls of its own, no storage, no `eval` and no `Function` built from text.
- Nothing is built.

## What the sealed setup still has to prevent

- Any network use. The sandbox has no network.
- Reading or writing outside the run folder.
- Running out of memory or processor time: keep the limits on time, memory and processes.

Result: may run
