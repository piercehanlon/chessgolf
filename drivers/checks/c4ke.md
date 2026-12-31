# Safety record: c4ke

Source key: `git:https://github.com/citrus610/c4ke`
Saved copy: `github/citrus610__c4ke-ca95d3ac5e59.tar.gz`
SHA-256 of the saved copy: `441ee36a30efe9bb35fe66e740dbfea99f3292b5c7d3d00e222cfdac5d8ec3de`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build command in `c4ke.engine` compiles. It was made by reading them. Nothing
from the archive was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `src/main.cpp` | `41ca8bb27e7bb23e15e514ca17296882565fd587cb2763d7dc89ed89392117ef` |
| `src/search.cpp` | `67abc9033a3e45b0bc2c33282ac2538d137a64e74b85893fe537ca7891bf628b` |
| `src/board.cpp` | `5f2acaba8e393bd698b54f8e0eb2cfb43dc5e0dbeb7d8ec3473f8b874e02f6d0` |
| `src/eval.cpp` | `3640ff1159c4dad134a097b91b6008686f82011a5e3f479bf9f69952fd9e75c7` |
| `src/chess.cpp` | `64aa81c40b819e6be7507ab92f4a44104db9a0141b88ce3545369244a76102d2` |
| `makefile` | `dce80db80b652439290ba4a5d1359b4f5daccadecb800c39050fcdeec0cf22a3` |
| `compress.sh` | `ed80ba081c73269e88cff64ab04df402af8c85c932954a8bd5fd461fc8f4859f` |
| `launcher.sh` | `28b51c30fef7d83dd27e611624984486a752dac6d377adc080f3d1128eb281f1` |
| `check.sh` | `2cedc16d2edf4f28316853d4bc312d3de104d42c7e57340b7087f96f0328f8fd` |
| `README.md` | `09a749325b5b620c8b6b2ac92e596960a776fa9e71169332c23a999b1586402e` |

## Not read

`minifier/`, `tuner/`, `logo.png` and `LICENSE`. Our build uses none of them. `launcher.sh` is not used: it unpacks,
compiles and runs a source in a temporary file.

## What was found

- Build command: one `g++` call on `src/main.cpp`. Run command: `./engine`.
- Standard headers only. No file is opened, no program started, no network used and no environment variable read. No inline
  assembly and no code that runs during the build.
- It reads commands from standard input and writes to standard output. The clock is read with `clock_gettime`. It starts
  one search thread.
- Memory faults are possible: the list of past positions holds 264 entries and is not checked. These are faults, not hidden
  behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
