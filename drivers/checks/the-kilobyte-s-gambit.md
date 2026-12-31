# Safety record: The Kilobyte's Gambit

Source key: `https://vole.wtf/kilobytes-gambit/`
Saved copy: `web/vole.wtf/kilobytes-gambit`
SHA-256 of the saved copy: `6480c6d7ec3ff97298cde73ec0b6a5fff75c6733a3256897ef74c33aa85145de`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the commands in `the-kilobyte-s-gambit.engine` use. It was made by reading them. Nothing from the download was run before this record was written.

## Files

| File | SHA-256 |
| --- | --- |
| `index.html (the saved page)` | `6480c6d7ec3ff97298cde73ec0b6a5fff75c6733a3256897ef74c33aa85145de` |

## What was found

- One page. All its inline scripts were read: the engine (script 3) and the display (script 5). The HTML and styles were only looked through.
- The page names `/_common/common.js`, style sheets, fonts and pictures on its own site, and a statistics script at `cdn.usefathom.com`. None of them is in the saved copy, and the sandbox has no network.
- No network calls of its own, no storage, no `eval` and no `Function` built from text.
- Nothing is built.

## What the sealed setup still has to prevent

- Any network use. The sandbox has no network.
- Reading or writing outside the run folder.
- Running out of memory or processor time: keep the limits on time, memory and processes.

Result: may run
