# Safety record: M4sseur

Source key: `git:https://github.com/Diazepawn/M4sseur`
Saved copy: `github/Diazepawn__M4sseur-470fa53925c1.tar.gz`
SHA-256 of the saved copy: `f69bb2a48291903a23c42a1b1edb1e51c8410d3904b76cc567a97d370aae68f7`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build command in `m4sseur.engine` compiles or includes. It was made by reading and
searching them. Nothing from the archive was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `src/main.cpp` | `ecc6fd2e21d7da8fc3c6eafbc587f7f89dd64c481dd7131032c24d7eec2b33ee` |
| `src/common.h` | `0ba2947e5d59ff5116588673d7765a857dfdd828bdd20993df6c6e33d5a51427` |
| `src/random.h` | `111f750c45ab641ca5de7f875521545a76b98e4a7d6ad372bd0ddc820937db20` |
| `src/movelist.h` | `76e47aa923b5176cc83c14c3da2881a714eb1acbfb1f3b3e89cb0db998e44301` |
| `src/movegen.h` | `bb8ba85d00be7aac464fe30e22f0a7a659c1722dbd98e1a3bacbef3afb4ce333` |
| `src/position.h` | `dfa0b470ad07cc7c0b8c06c64d8673062efcefe8a57fb854685965834cbdb1fa` |
| `src/fen.h` | `8f66f202bfce2916b987d4c4d673cf8e2c2a7913eb53d4d3ab506b131a7c4e66` |
| `src/ttable.h` | `e0956dfe8dad70b64f24c17c5fd878ec06879a3ce58ba0623ab7516be05fe176` |
| `src/eval.h` | `0e7c4e15ced62496f2b9c3cf3f172d4bbebdd8ef18b5a1b920d6834fc6dfebb1` |
| `src/search.h` | `6b648ac2560e0a97eab42ec69c9e4b54fc25c6c9f6abe6982ec433ee84d47733` |
| `lbuild_linux.sh` | `e5c02b8b15cb1784f3558ca93dbb132c037c312203835dc2e3707c6547692819` |
| `README.md` | `774c9bc8b614e7bb9e9c63ba3ecd0aa65d2013bf4f6660da2aa2e90962c1b2fd` |

## Read in part, the rest searched

| File | SHA-256 |
| --- | --- |
| `src/tables.h` | `dd51e86bff4e35dd0f0d0f40984262b53f6cc85ab4ff741c876b6d449be52f1a` |
| `src/dump.h` | `3853716ca8e627e02166d2f398a6479583347a18677f0af45c2076e9c0b5d263` |
| `src/testing.h` | `6d89dc96ad970c7d3a98c9adb25dccb5d4495ba666e1c7a1238a3e61e368a275` |
| `src/training.h` | `5abaa9e751525ee6733582829f355d3f79f2d9480b35efd021214a6785210601` |

Of `tables.h` the start was read. Of the other three the preprocessor lines were listed: each puts its code inside
`#ifdef DUMP`, `TEST` or `TRAIN`, and our build defines none of them. `testing.h` and `training.h` read and write data files
in that case only.

## Not read

`nanosrc/`, the project files of Visual Studio, the other scripts except `compress.sh`, `launcher.sh`, `lbuild_tcec.sh` and
`build_linux.bat`, which were read and are not used, the pictures and `LICENSE`.

## Search patterns

Searched in all files of `src/`: `fopen`, `ifstream`, `ofstream`, `fstream`, `system(`, `popen`, `exec`, `fork`, `socket`,
`getenv`, `filesystem`, `remove(`, `asm`, `__attribute`, `#pragma`. The only matches in code that our build compiles are words
in comments.

## What was found

- Build command: one `g++` call on `src/main.cpp`. Run command: `./engine`.
- In our build no file is opened, no program started, no network used and no environment variable read. No inline assembly
  and no code that runs during the build.
- It reads commands from standard input and writes to standard output, reads a steady clock, takes 8 GiB of memory and
  starts 8 search threads.
- Memory faults are possible: move lists and input lines are not checked for length, and at the end of the input it reads on
  without end. These are faults, not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
