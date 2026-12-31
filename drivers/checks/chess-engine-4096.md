# Safety record: chess-engine-4096

Source key: `git:https://github.com/rahmatovkomiljon7-cmyk/chess-engine-4096`
Saved copy: `github/rahmatovkomiljon7-cmyk__chess-engine-4096-77d44b5c8c5a.tar.gz`
Commit: `77d44b5c8c5a2dbe892a7554d41a4568ddb60056`
SHA-256 of the saved copy: `122ad32750a635e68d4aa92ad94ca895cac2c1a23dbf667b66b0821272ce2f6e`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record was made by reading the files. Nothing from the archive was run before it was written.

## Files read completely

`main.py` (the only program) and `README.md`. Not read: `LICENSE` and `.gitignore`.

## What was found

- Run command: `python3 main.py 5 <FEN>`, started once for each position by a shell loop. Nothing is built.
- `main.py` imports only `sys`. No file or network use, no other programs, no environment variables, no `eval` or `exec`.
- The depth and the position come from the command line. The position table grows with the search and is bounded by the memory limit.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or writing outside the engine's folder and the private temporary folder.
- Running out of memory or processor time: keep the memory, process and time limits.

Result: may run
