# Safety record: Sunfish, first version

Source key: `https://raw.githubusercontent.com/thomasahle/sunfish/83d675df2f51cd2c66cc765919da7425500a29b6/sunfish.py`
Saved copy: `web/raw.githubusercontent.com/thomasahle__sunfish__83d675df2f51cd2c66cc765919da7425500a29b6__sunfish.py`
SHA-256 of the saved copy: `421720569e3e6446368036a70ff2a476b3522c970307f4a0698397b341e007cb`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record was made by reading the file. Nothing was run before it was written.

## Files read completely

The saved file, a single program of 451 lines.

## What was found

- Run command: `python3 sunfish.py`. Nothing is built.
- It imports only standard library modules: `__future__`, `re`, `sys`, `time`, `itertools` and `collections`.
- No file or network use, no other programs, no environment variables, no `eval` or `exec`. It reads moves from standard input.
- The tables grow up to 10 million entries, so memory use can be high in a long search. The memory limit bounds it.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or writing outside the engine's folder and the private temporary folder.
- Running out of memory or processor time: keep the memory, process and time limits.

Result: may run
