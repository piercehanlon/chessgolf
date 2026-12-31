# Safety record: Ethereal

Source key: `git:https://github.com/AndyGrant/Ethereal`
Saved copy: `github/AndyGrant__Ethereal-0e47e9b67f34.tar.gz`
SHA-256 of the saved copy: `46ac749697f33271c24afb0d501092ab4f3b6986b37573f6c42cd728d34766bf`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers the files that the build command in `ethereal.engine` compiles or includes. It was made by reading and
searching them. Nothing from the archive was built or run before it was written.

## Files read

| File | SHA-256 | Part read |
| --- | --- | --- |
| `src/uci.c` | `d5bd2ae07fbebcff7544a91ae2ecdc7ceddf264de4f9bd9169079d07229b8dd3` | `main`, the commands and options, reading `go` |
| `src/cmdline.c` | `2b9907e4d21aa504ccc3f8367815163693606f32edccaeeb15aa69fcd6b6423b` | the commands of the command line |
| `src/network.c` | `c58715b75d5de7a6a820ddb8a83bf8486f988f9dd00cd794451dc251feff6b6f` | how the network table is included and read |
| `src/makefile` | `3026aff5b2d7b60e4de8f0bbc51524ec037f683977378ec718829087f0c8b4ae` | completely |

Also read: the part of `src/pgn.c` that opens files and the part of `src/pyrrhic/tbprobe.c` that opens and maps table
files. All compiled files and their headers were searched for file access, program starts, network calls, environment
variables, signals, inline assembly and pragmas. The move generation, the search, the evaluation and the other code were
not read line by line. `bench.csv` and `pknet_224x32x2.net` are text that is compiled into the program.

## Not read

The `nnue/*.c` files, `src/perft/`, the picture and the document. The build does not use them.

## What was found

- Build: one `gcc` command. No script of the download runs; the makefile is not used.
- No network use, no program started, no environment variable read, no inline assembly.
- Files are opened only on request: a command line argument (`bench`, `evalbook`, `nndata`), which the run line does not
  give, or the options `EvalFile` and `SyzygyPath`, which the driver does not send. `tuner.c` reads a file only in a build
  with `-DTUNE`, which ours is not.
- Long input lines can overrun fixed buffers, which is a fault and not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folder.
- A crash or endless work: keep the memory, process and time limits.

Result: may run
