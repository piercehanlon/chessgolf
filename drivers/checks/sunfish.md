# Safety record: Sunfish

Source key: `git:https://github.com/thomasahle/sunfish`
Saved copy: `github/thomasahle__sunfish-e396948acbd8.tar.gz`
Commit: `e396948acbd80cdcbad3dccfb07e878fba9df8f4`
SHA-256 of the saved copy: `98cf86915ab7cb19d8895ff0a04acb9e81d0a98ace35cbc8e63c3b72be6fc617`
This matches the checksum listed in `sources.json`.
Date: 2026-12-28

This record covers only the files that the commands in `sunfish.engine` use. It was made by reading them. Nothing from the archive was built or run.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `sunfish.py` | `5d9ba12a615e6394b634b22ca2ad33fd4720bb6ca38e327717be7891060e2819` |
| `sunfish_ui/__init__.py` | `cd91854c568446bd045e530980a97568b499f239ea05a3c0095273852bcbad5e` |
| `sunfish_ui/uci.py` | `43026e9b66865df51303043adfbcbde54e99bcbdd7b065444a31b6e7d6426bbb` |

## Only searched

All other files: `tests/`, `tools/`, `nnue_4k/`, `formal/`, `docs/`, `.github/`, `compressed.py`, the files in the top folder and `sunfish_ui/fancy.py`. The run command loads none of them.

Among them are programs that use the network, start other programs or set up servers, for example `tools/deploy.sh` (lines 87 to 91), `tools/lichess/setup.sh` (lines 16 to 28), `tools/lichess/gcp-create.sh` (lines 13 to 25) and `nnue_4k/lichess/setup.sh` (lines 38 to 82). There are also network weight files, images and a PDF. None of these may be run without a separate check. A contributor guide in the top folder holds working rules for people changing the code; it was treated as data.

## What was found

- Run command: `python3 -u sunfish.py`. Nothing is built.
- `sunfish.py` line 591 imports `sunfish_ui.uci`. Together with it, the three files import only standard library modules: `time`, `itertools`, `collections`, `sys`, `os`, `re`, `random`, `concurrent.futures`, `threading` and `functools`.
- No file in the archive's top folder has the name of one of those modules, and the archive holds no compiled Python, `.pth` or site customisation file.
- No network use, no other programs started, no files opened, and no `eval` or `exec` of text in the Python code.
- `sunfish.py` lines 1 to 16 are a header that is shell code if the file is started directly: it looks for `pypy3` or `python3` and runs the file with it. Under the run command Python treats it as a string.
- `sunfish_ui/uci.py` lines 113 to 148 read settings from environment variables named `TM_*`. The sealed setup clears the environment, so the defaults apply.
- `sunfish_ui/uci.py` lines 697 to 705 let the caller change the named search settings and the table size.
- Memory use grows with the table size (`Hash`), and `go perft` has no time limit. An endless search stops after 600 seconds (line 27).
- `compressed.py` is readable source in a shorter form. It is not used.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running out of memory or processor time: keep the memory, process and time limits.

Result: may run
