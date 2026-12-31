# Safety record: Pytteliten

Source key: `git:https://github.com/crippa1337/Pytteliten`
Saved copy: `github/crippa1337__Pytteliten-ba711c475cff.tar.gz`
SHA-256 of the saved copy: `126dc6d5110c96a3c8fce045d4cb33cce62252f480e688247cfaee23bcba8931`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the file that the build command in `pytteliten.engine` compiles. It was made by reading it. Nothing
from the archive was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `main.cpp` | `b11039496eadf007d006ed11e4112ff3824f9324d042df34badf6256ccb96bdb` |
| `Makefile` | `e1b27b9bcf1d752af2913267d1340ca9cd788e28fe1d38e53fc929858eb6e0d2` |
| `CMakeLists.txt` | `32e2e7abac06a51989f7066bc1a9ff5e999a8f7867e3b2730ffa9a6bb80b84b1` |
| `build.sh` | `d105c7fd8d260308690f972df73a1869749336b04eca68ccef88beaf49a60272` |
| `minifier/launcher.sh` | `138466761855bf5d53a78e7f986f6d6ec3851521ef2e263bf5154441c2d956f9` |
| `README.md` | `381e9dfba4be282b14702f1c2d3c6ac9b2cecf8f5423b384771e931ecfaeb41c` |
| `.github/workflows/check-size.yml` | `6b5e74a3a878a28e621a8d71580e8c1898ac3acc3d802bcd6eade7fa59550326` |

Empty lines were left out of the reading.

## Not read

`minifier/minifier.py`, `minifier/minifier.md` (only searched for signs and notation), `LICENSE`, `.clang-format` and
`.gitignore`. No command of our build uses them. `build.sh` and `minifier/launcher.sh` are not used either: the script
runs the minifier and the launcher unpacks, compiles and runs a source in a temporary file.

## What was found

- Build command: one `g++` call on `main.cpp`. Run command: `./engine`.
- Standard headers only. No file is opened, no program started, no network used and no environment variable read. No inline
  assembly and no code that runs during the build.
- It reads commands from standard input and writes to standard output, and reads a steady clock.
- Memory faults are possible: move lists hold 256 moves and are not checked, an empty input line and a short `go` line are
  indexed past their end. These are faults, not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
