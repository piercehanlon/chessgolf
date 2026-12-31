# Safety record: ChesSkelet JS

Source key: `git:https://github.com/maksimKorzh/chesskelet-js`
Saved copy: `github/maksimKorzh__chesskelet-js-8f3bab2c4faa.tar.gz`
Commit: `8f3bab2c4faa58897c678d0c813cd2c293e3d617`
SHA-256 of the saved copy: `a07ce07e6eb3fd2c79fbfd6e3c2e2386eaab9a922945f729cae4c5d85c657153`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the commands in `chesskelet-js.engine` use. It was made by reading them. Nothing from the download was run before this record was written.

## Files

| File | SHA-256 |
| --- | --- |
| `chesskelet.html` | `e236e189c7b41d260b9710ca2b25973b8934e973911554c9f9ba3c41818d7f0c` |

## What was found

- One page with one script, read completely. It loads no other file.
- No network, storage, `eval` or `Function`. It listens to the keyboard, writes the typed keys and the board into the page with `innerHTML` and uses `alert`.
- Nothing is built.

## What the sealed setup still has to prevent

- Any network use. The sandbox has no network.
- Reading or writing outside the run folder.
- Running out of memory or processor time: keep the limits on time, memory and processes.

Result: may run
