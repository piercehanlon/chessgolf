# Safety record: GNU Chess 5

Source key: `https://ftp.gnu.org/gnu/chess/gnuchess-5.08.tar.gz`
Saved copy: `web/ftp.gnu.org/gnu__chess__gnuchess-5.08.tar.gz`
SHA-256 of the saved copy: `c4e49e0dec210f5d131a02ff89588b482787cd702a08456791ba9100b4c6ffc0`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build command in `gnu-chess-5.engine` compiles. It was made by reading them.
Nothing from the archive was built or run before it was written.

## Files read

| File | SHA-256 |
| --- | --- |
| `src/main.c` | `7edf152b4c87ca3727cfd3b66bdbbcf09a96512d45fccf3c857ee21875bcf94d` |
| `src/input.c` | `969d9dbb15e26dad342943fe666609bf8a2cab7df2700fceb2be3aea4830d91a` |
| `src/book.c` | `443aac90d72c903d7aff29cc561b0d12a212a6fb6c232526e7c1df3b9d7efe94` |
| `src/cmd.c` | `f1bcaca7e9bd1794cd1db16574cc08ce5ce0cd7087c9ad006f754debdbce677d` |
| `src/players.c` | `a4fb80b34193777586eeaf9f6837bf91f1f1c267f46535593ac9391720cb70c5` |
| `src/Makefile.am` | `238fbd0399df27d3e58b8f9f638cf92e6dd03556bb397a91924eecfa12909f07` |

The start, the input thread, the book and the parts of the commands that write files were read. All compiled files were
searched for file access, program starts, network calls, environment variables and inline assembly. The move generation,
the evaluation, the search and `lexpgn.c`, which a scanner generator wrote, were not read line by line.

## Not read

`configure`, the makefiles, `book/`, `doc/`, the script `gnuchessx` and `lexpgn.l`. The build runs none of them and does
not compile them.

## What was found

- Build commands: `touch src/config.h src/GCint.h` and `gcc -O2 -std=gnu89 -fcommon -Isrc -include stdint.h -DVERSION='"5.08"' -o gnuchess-bin src/atak.c src/book.c src/cmd.c src/epd.c src/eval.c src/genmove.c src/getopt.c src/getopt1.c src/hash.c src/hung.c src/init.c src/input.c src/iterate.c src/main.c src/move.c src/null.c src/output.c src/players.c src/pgn.c src/ponder.c src/quiesce.c src/random.c src/repeat.c src/search.c src/solve.c src/sort.c src/swap.c src/test.c src/ttable.c src/util.c src/lexpgn.c -pthread`. Run command: `./gnuchess-bin xboard`.
- Standard headers, POSIX threads, signals and time. No program is started, no network used, and there is no inline
  assembly. No code of the download runs during the build. The only environment variable read is `POSIXLY_CORRECT`, by the
  option reader.
- Files: it reads the book `book.dat` if there is one. It writes files only on commands: `name` starts `log.NNN`, a result
  or a save command writes a game file and `players.dat`, and book building writes `book.dat`. All names are in the current
  folder or typed by the user.
- A long line can overrun fixed buffers. This is a fault, not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
