# Safety record: sunfish.js

Source key: `git:https://github.com/foo123/sunfish.js`
Saved copy: `github/foo123__sunfish.js-27840ed25d24.tar.gz`
Commit: `27840ed25d2498ac4a8b78bf6d35207fac073721`
SHA-256 of the saved copy: `5d8de93f8459a9932df740275f47b3df95eac16f2d81b17b9853647bf4c400a5`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the commands in `sunfish-js.engine` use. It was made by reading them. Nothing from the download was run before this record was written.

## Files

| File | SHA-256 |
| --- | --- |
| `sunfish.js` | `4044a8d2083964e01fa42cf56231554331b8abcc74741a24fab9d4a916ca9f6a` |

## What was found

- Read: the start of the file and lines 640 to the end (the command interface and the export). The board, table and search code between lines 40 and 640 was not read line by line.
- The whole file was searched for `require`, `process`, `fetch`, `eval`, `Function`, `importScripts`, `readFile`, `child_process` and `XMLHttpRequest`. The only module loaded is `node:perf_hooks`, for the time. No file, network, process or environment access.
- `onmessage` is set only inside a web worker, which is not used.
- No build. The command line of the engine file reads standard input and hands each line to `engine`.

## What the sealed setup still has to prevent

- Any network use. The sandbox has no network.
- Reading or writing outside the run folder.
- Running out of memory or processor time: keep the limits on time, memory and processes.

Result: may run
