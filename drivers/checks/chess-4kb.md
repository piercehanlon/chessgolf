# Safety record: chess-4kb

Source key: `git:https://github.com/thisdopexyz/chess-4kb`
Saved copy: `github/thisdopexyz__chess-4kb-8b8b2a541c78.tar.gz`
Commit: `8b8b2a541c784e936cd38bddfeb73b09d4a12413`
SHA-256 of the saved copy: `097d97a73056b2e0033f329ac40b878d20c86ed8ff5a310ff49724aecf4d0e0b`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record was made by reading. Nothing from the archive was run before it was written.

## Files read completely

`engine.py` is a short loader around packed data. The data was only decompressed, with our own few lines that read the
literal and execute nothing, and the resulting source (10,743 bytes) was read completely. Also read: `README.md`,
`scripts/check_size.py` and the start of the file in `transcripts/`.

## Not read

`src/engine_compact.py` and `src/engine_dev.py`. The run command does not use them.

## What was found

- Run command: `python3 engine.py`. Nothing is built. It executes the unpacked source in memory with `exec`.
- The unpacked source imports only `sys` and `time`. No file or network use, no other programs, no environment variables.
- It talks UCI over standard input and output.
- The transcript in the archive describes work by an assistant; it was treated as data.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or writing outside the engine's folder and the private temporary folder.
- Running out of memory or processor time: keep the memory, process and time limits.

Result: may run
