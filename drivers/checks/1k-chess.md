# Safety record: 1K chess

Source key: `https://web.archive.org/web/20151228100454/http://1kchess.an3.es/play-level-1k`
Saved copy: `web/web.archive.org/web__20151228100454id___http_____1kchess.an3.es__play-level-1k`
SHA-256 of the saved copy: `446ac90005d483f27eb65d1f3399ee0f982ca14627931e004842c7635289f7e7`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the commands in `1k-chess.engine` use. It was made by reading them. Nothing from the download was run before this record was written.

## Files

| File | SHA-256 |
| --- | --- |
| `index.html (the saved page)` | `446ac90005d483f27eb65d1f3399ee0f982ca14627931e004842c7635289f7e7` |

## What was found

- One page of 8 kB, read completely.
- It names an advertising script at `pagead2.googlesyndication.com`, which is not in the saved copy; the sandbox has no network.
- One `setTimeout` is given fixed text of the engine itself, which the browser runs as code.
- `document.write` writes the current year.
- No network calls of its own, no storage, no `eval` and no `Function` built from text.
- Nothing is built.

## What the sealed setup still has to prevent

- Any network use. The sandbox has no network.
- Reading or writing outside the run folder.
- Running out of memory or processor time: keep the limits on time, memory and processes.

Result: may run
