# Safety record: nano-fish

Source key: `git:https://github.com/suryaj13/nano-fish`
Saved copy: `github/suryaj13__nano-fish-8d5bdb7f765d.tar.gz`
Commit: `8d5bdb7f765dc9d03b1b6dd81f8e83f8642680d6`
SHA-256 of the saved copy: `9d418d23c34857e2f46be6b32439c5f01da9d2a4534b32cf6e029f02edfdf538`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the commands in `nano-fish.engine` use. It was made by reading them. Nothing from the download was run before this record was written.

## Files

| File | SHA-256 |
| --- | --- |
| `docs/core/chess.js` | `e6c12193c2273aa0e60ed2fd09a36623d46bda46e67055bcafbc16d8a22ad4d7` |
| `docs/core/search.js` | `44e6f24ba301924597c556326fc76486d0e23e59bd5435c7d034c556aa67312a` |
| `docs/worker.js` | `fcbe53557a33c19cf73f2d4b0d76857edbab69ec8fb3a9fd43770da9825f57f1` |
| `docs/app.js` | `2b18c965a2c2dde894ba4a5254ef545ef5995bf8b404a72c876b3a396e0dc7dc` |

## What was found

- Read completely: `docs/core/chess.js`, `docs/core/search.js` and `docs/worker.js`. The command line loads only the first two.
- `docs/app.js` is the page: it is counted and kept but never loaded. Its first 130 lines were read and all of it was searched for `fetch`, `eval`, `Function`, `XMLHttpRequest`, `WebSocket`, storage and `process`; none was found.
- No file, network, process or environment access in the files that run. The only imports are between the two files.
- No build.

## What the sealed setup still has to prevent

- Any network use. The sandbox has no network.
- Reading or writing outside the run folder.
- Running out of memory or processor time: keep the limits on time, memory and processes.

Result: may run
