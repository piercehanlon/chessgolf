# Safety record: Toledo Javascript Chess, shortened

Source key: `git:https://github.com/cuneytinan/FideLite`
Saved copy: `github/cuneytinan__FideLite-ee4f904d948a.tar.gz`
Commit: `ee4f904d948a0823ae0742fc6234ec7617b0b7c4`
SHA-256 of the saved copy: `84df948685158c96386d7550e866ebd035d25dbc72a637bbe516c684aa185d78`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the commands in `toledo-javascript-chess-shortened.engine` use. It was made by reading them. Nothing from the download was run before this record was written.

## Files

| File | SHA-256 |
| --- | --- |
| `builds/special/Toledos-ES6-optimized.html` | `8c573e756d11c66f0e5506779b9573a33782c32f5955d1c925493f0e095e07b7` |

## What was found

- One page of 2 kB with one script and one style, read completely.
- It loads no other file. The script writes its own table with `document.write` and `innerHTML`.
- No network calls (`fetch`, `XMLHttpRequest`, `WebSocket`), no storage or cookies, no `eval` and no `Function` built from text.
- Nothing is built. The browser is started without its own sandbox, so the outer sandbox is the protection.

## What the sealed setup still has to prevent

- Any network use. The sandbox has no network.
- Reading or writing outside the run folder.
- Running out of memory or processor time: keep the limits on time, memory and processes.

The other files of the archive were not read. No command uses them.

Result: may run
