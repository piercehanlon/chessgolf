# Safety record: P4wn

Source key: `git:https://github.com/douglasbagnall/p4wn`
Saved copy: `github/douglasbagnall__p4wn-fcdda9f5d7ae.tar.gz`
Commit: `fcdda9f5d7ae34bbbacc4caacdc78507b6a20394`
SHA-256 of the saved copy: `32ec95bc6f536b3b95030362833a4304356deabfe7a107948733fb38699adaf9`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the commands in `p4wn.engine` use. It was made by reading them. Nothing from the download was run before this record was written.

## Files

| File | SHA-256 |
| --- | --- |
| `src/engine.js` | `c2cefc1f3ddad2c7350208c9007b805d4b903985f461f325e7691b1a0db7b022` |
| `src/display.js` | `e8cd94d78663b0e5f54cf83fc3358a7cfc7c1ccbe436c16faeeb539b09c6c51f` |

## What was found

- The command line loads only `src/engine.js`. Read: its start (the log function), the parts for moving, notation, searching and starting a game. The other parts were searched only.
- `src/display.js` is the page: it is counted and kept but never loaded. The parts that move and search were read.
- Both were searched for `require`, `process`, `fetch`, `eval`, `Function(`, `XMLHttpRequest`, `WebSocket`, `importScripts` and storage. None was found. `display.js` reads `window.location.search`; it does not run here.
- No file, network, process or environment access. No build. The archive holds links inside `website/` that point inside the archive; nothing uses them.

## What the sealed setup still has to prevent

- Any network use. The sandbox has no network.
- Reading or writing outside the run folder.
- Running out of memory or processor time: keep the limits on time, memory and processes.

Result: may run
