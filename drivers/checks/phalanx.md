# Safety record: Phalanx

Source key: `https://deb.debian.org/debian/pool/main/p/phalanx/phalanx_25.orig.tar.gz`
Saved copy: `web/deb.debian.org/debian__pool__main__p__phalanx__phalanx_25.orig.tar.gz`
SHA-256 of the saved copy: `b3874d5dcd22c64626b2c955b18b27bcba3aa727855361a91eab57a6324b22dd`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build command in `phalanx.engine` compiles. It was made by reading them. Nothing
from the archive was built or run before it was written.

## Files read

| File | SHA-256 |
| --- | --- |
| `phalanx.c` | `ba1bbfeaa9fec7bc85fd9428bca6f729e4fabbaa6e1a9cf7da1a9e457cac94dd` |
| `io.c` | `8ea2ba3b9446e198e7cc81601e31cc6fabaab0dfb80ff222f11a53106d4e7c6b` |
| `phalanx.h` | `64d8cfe376f037ed02131d18cf7a37601c62e8d65eabe32d1b35f1354ea944bc` |
| `book.c` | `9310040eef70618065fb71cb05b5f384756696ffde8b810a7ccee77b1d3339c0` |
| `learn.c` | `2e6002713177e494e20d978987d28bfbe0aaf8302221a85f141af75df4e944f3` |
| `bcreate.c` | `0efa0ee8754c8ee83d3a59ea9e962bb461d39397d04d240c10700789b2bbbde7` |
| `makefile` | `0bf52507f3b3a4e68b77cf06d09100dd14b9d1a83ba55f6b27c73f176fea5f60` |

The parts of `phalanx.c` with the options, the book files and the start, and the parts of `io.c` with the commands that
reach files or signals, were read. All compiled files were searched for file access, program starts, network calls,
environment variables and inline assembly. The move generation, the evaluation and the search were not read line by line.

## Not read

The files `*.phalanx`, `phalanx.eng`, `getopt.c`, `README`, `HISTORY` and `COPYING`, and the other saved copy of the same
program from SourceForge. No command uses them.

## What was found

- Build command: `gcc -O3 -Wall -std=gnu89 -D_GNU_SOURCE -o phalanx-bin phalanx.c bcreate.c search.c io.c data.c evaluate.c genmoves.c moving.c hash.c static.c levels.c book.c killers.c endgame.c learn.c easy.c`. Run command: `./phalanx-bin`.
- Standard headers, POSIX time, signals and file status. No program is started, no network used and there is no inline
  assembly and no code that runs during the build.
- Files: at the start it looks for two books and a file of opening names, in folders that the variables `PHALANXPBOOKDIR`,
  `PHALANXSBOOKDIR` and `PHALANXECODIR` name, in the current folder, or in `/usr/local/lib/phalanx`, and only reads them. It
  writes a learning file only with `-l+`, a log only with `-g`, and `notfound.fin` only for a test position given as a line
  that is a FEN alone. The command `bcreate` on the command line builds a book and writes, removes and renames book files in
  the current folder. The run command gives no options, so none of this writing happens.
- A long line or a long book path can overrun fixed buffers. These are faults, not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
