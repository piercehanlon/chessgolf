# Safety record: micropython-sunfish

Source key: `git:https://github.com/jacklinquan/micropython-sunfish`
Saved copy: `github/jacklinquan__micropython-sunfish-b1dc29f98411.tar.gz`
Commit: `b1dc29f98411e78eb9b723b36cc6d622cd9c5fb9`
SHA-256 of the saved copy: `3726b2fb6cd1005a4aba8ff815a267b3ec049a81d0b17fbeadf5f95cbeb36b40`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record was made by reading the files. Nothing from the archive was run before it was written.

## Files read

`sunfish.py`, all of its code (the number rows of the square tables and most comments were skimmed), `README.md` and `package.json`. Not read: `LICENSE`, `.gitignore` and `.gitattributes`.

## What was found

- Run command: `python3 -c` with two replacements for MicroPython's clock functions, then `sunfish.py`. Nothing is built.
- `sunfish.py` imports only `re`, `time`, `collections` and `gc`.
- No file or network use, no other programs, no environment variables, no `eval` or `exec`. It reads moves from standard input.
- `package.json` is for the MicroPython installer, which fetches from the network. It is not used.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or writing outside the engine's folder and the private temporary folder.
- Running out of memory or processor time: keep the memory, process and time limits.

Result: may run
