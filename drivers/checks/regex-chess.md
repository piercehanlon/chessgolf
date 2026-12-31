# Safety record: Regex Chess

Source key: `git:https://github.com/carlini/regex-chess`
Saved copy: `github/carlini__regex-chess-5401b161d38f.tar.gz`
Commit: `5401b161d38f5dd7e442c47d7a98a7bd54df7735`
SHA-256 of the saved copy: `6b176a20cf74e961f6cd3bbada7eccac56b334b94c04238ed2409dd706a2fdea`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

This record covers only the files that `regex-chess.engine` uses. It was made by reading them and by checking the data
file with a script that only parses it. Nothing from the archive was built or run before it.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `main.py` | `4163a220330ffb7974c94f9ae87d8d786efec6c78b26afd1123ae6abce23d605` |

## Parsed and searched

| File | SHA-256 |
| --- | --- |
| `regex-chess.json` | `f37bf4402a87ead0b83738bf4e50a5d3a34d132ec0fc3c0c8add3cc3a2d5dada` |

`regex-chess.json` is too long to read line by line (6.6 MB). A script parsed it: it is a list of 84,690 pairs of
strings. Its only characters outside printable ASCII are line ends, the lines of the board frame and the chess signs.
`main.py` uses each pair only as the pattern and the replacement of `re.sub`, which cannot run code.

## Not used

`chess_engine.py`, `compiler.py`, `instruction_set.py` and `write_regex_json.py` make the list and are not needed to
play. `tests.py`, `test_pgn.py` and `README.md` are not used either.

## What was found

- The author's command is `python3 main.py`. Nothing is built.
- `main.py` imports `readline`, `json` and `re`, opens only `regex-chess.json`, reads typed lines and prints.
- No file is written, no other program is started, no network is used.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on without end or using too much memory (a pattern can take very long): keep the time and memory limits.

Result: may run
