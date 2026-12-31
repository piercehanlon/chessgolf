# Safety record: ToledosOpponentbyMe

Source key: `git:https://github.com/cuneytinan/FideLite`
Saved copy: `github/cuneytinan__FideLite-ee4f904d948a.tar.gz`
Commit: `ee4f904d948a0823ae0742fc6234ec7617b0b7c4`
SHA-256 of the saved copy: `84df948685158c96386d7550e866ebd035d25dbc72a637bbe516c684aa185d78`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the commands in `toledosopponentbyme.engine` use. It was made by reading them. Nothing from the download was run before this record was written.

## Files

| File | SHA-256 |
| --- | --- |
| `builds/special/ToledosOpponentbyMe.html` | `bf1c5a21450059e49d56d38b2f65cda379d207cb813812946afbe0d42cbe3e5f` |
| `builds/special/L1_1250elo.html` | `eef99d6f1dfb8208dc327b8d5f7a4338bc7d17f0b29a4e09b372ec2be9416ce5` |

## What was found

- Two pages of 2 kB each with one script and one style, read completely.
- They load no other file. The scripts write text that they make themselves into the page with `innerHTML`; no outside input reaches it.
- No network calls (`fetch`, `XMLHttpRequest`, `WebSocket`), no storage or cookies, no `eval` and no `Function` built from text.
- Nothing is built. The browser is started without its own sandbox, so the outer sandbox is the protection.

## What the sealed setup still has to prevent

- Any network use. The sandbox has no network.
- Reading or writing outside the run folder.
- Running out of memory or processor time: keep the limits on time, memory and processes.

The other files of the archive were not read. No command uses them.

Result: may run
