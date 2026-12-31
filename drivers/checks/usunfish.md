# Safety record: uSunfish

Source key: `git:https://github.com/fizban99/micropython-usunfish`
Saved copy: `github/fizban99__micropython-usunfish-a68d26c8422f.tar.gz`
Commit: `a68d26c8422f9579dd56783095f9f84906e9509b`
SHA-256 of the saved copy: `0af51dfec3a8da3f452244b4932fef38871c679994097b4c1d1301bd035988d5`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers the files that `usunfish.engine` uses. Nothing from the archive was run before it was written.

## Files read

`uci.py` and `usunfish_common.py` in most parts (the long tables skimmed), `README.md` and `package.json`.
In `usunfish_engine.py` and `usunfish_gmv.py` only the imports and parts of the search and move helpers were read; all
three engine files and `uci.py` were searched for imports, file access, `eval`, `exec` and calls that start programs.

## Only listed or searched

`sunfish.py`, `sunfish_fancy.py`, `minifier.py`, `min/`, `tools/`, `docs/` and `img/`. The run command loads none of them.

## What was found

- Run command: `python3 uci.py`. Nothing is built.
- The four files import only `os`, `sys`, `random`, `time`, `gc`, `binascii`, `micropython` (absent here) and each other.
- No file or network use, no other programs, no `eval` or `exec` of text. They talk over standard input and output.
- The table size can be changed with a UCI option, within fixed limits. `go perft` has no time limit.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or writing outside the engine's folder and the private temporary folder.
- Running out of memory or processor time: keep the memory, process and time limits.

Result: may run
