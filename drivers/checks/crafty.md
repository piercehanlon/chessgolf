# Safety record: Crafty

Source key: `https://web.archive.org/web/2019id_/http://www.craftychess.com/downloads/source/crafty-25.2.zip`
Saved copy: `web/web.archive.org/web__2019id___http_____www.craftychess.com__downloads__source__crafty-25.2.zip`
SHA-256 of the saved copy: `337e00bab79c33739fbaa71cd26c65f986886ee0d8ce181f2cb62f2efd317710`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build command in `crafty.engine` compiles. It was made by reading parts of them.
Nothing from the archive was built or run before it was written.

## Files read

| File | SHA-256 |
| --- | --- |
| `crafty.c` | `c234f7ae17e7a1886d42d913e02de798e6a03715b06a35be8b3aa3fecb0c5f70` |
| `main.c` | `01414af0b2fa2bcd1d056178f268c582bccb00fb4e078550c460b0e5ca772d50` |
| `option.c` | `ef9d4625fab19a801268046998994e34db030fe74330ab5b6247324785ee5b13` |
| `init.c` | `96dc2f301a3a575956c4ac1995f11c8727e84eb5ad3d733499b180a88440e592` |
| `chess.h` | `fda2560f19529e288502e3abad46528478fc36dd839dd5242613c10200b04974` |
| `lock.h` | `e2fcd3de0f54d679dff84042530d5b8c1d43d81f24a69f8e75efade1acef59cd` |
| `Makefile` | `71b566ba14fcd7f9df1cb876df67b30e79791495c0a15c7ebe2949cafd045c4d` |

The parts that start the program, read its start files and environment variables, run other programs and answer the
`protover` command were read. All compiled files were searched for includes, file access, program starts, network calls,
environment variables and inline assembly. Most of the code, including the moves, the evaluation, the search, the book,
the test and position commands and the endgame tables, was not read line by line.

## Not read

`crafty.hlp`, the script `speak` and the second saved page about the program. No command uses them.

## What was found

- Build command: `gcc -O3 -march=x86-64-v3 -Wno-array-bounds -pipe -pthread -DUNIX -DSYZYGY -o crafty-bin crafty.c -lm`. Run command: `./crafty-bin xboard`.
- Standard headers, POSIX threads, signals and memory mapping. No network use was found and no code runs during the build.
  The inline assembly in `lock.h` and `tbprobe.c` is a lock and a bit scan.
- It can run programs with `system()`: a line that begins with `!`, which does nothing when it is started as an xboard
  program, and the script `./speak`, only after the command `speech on`, which the driver does not send. The script is not
  put into the run folder.
- Files: it reads `.craftyrc` in the current or the home folder, `crafty.cpf`, the books and endgame tables if they are
  there. It writes numbered `log` and `game` files in the current folder, and other files only on commands. It reads the
  variables `CRAFTY_BOOK_PATH`, `CRAFTY_LOG_PATH`, `CRAFTY_TB_PATH`, `CRAFTY_RC_PATH` and `CRAFTY_XBOARD`.
- Many lines are copied into fixed buffers. These are faults, not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
