# Safety record: Vice

Source key: `git:https://github.com/bluefeversoft/vice`
Saved copy: `github/bluefeversoft__vice-a89f82dcab34.tar.gz`
Commit: `a89f82dcab34b74481d6504312e3d52bbba44320`
SHA-256 of the saved copy: `18d4bcab05cbad4978bd903792b75cb4e376b88cf9d0391b2990026a2f60395f`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build command in `vice.engine` compiles. It was made by reading them. Nothing
from the archive was built or run before it was written.

## Files read

| File | SHA-256 |
| --- | --- |
| `Vice11/src/vice.c` | `0f6d9b59577a0cbbc3b51d864ef2f41373a4890f933ebdb09fe3228c89687dd7` |
| `Vice11/src/uci.c` | `95e7c30389807f35bfcf26a7ecbf55bfe20b0c6b6bd74ce65c7317e864a9178b` |
| `Vice11/src/misc.c` | `95767380085232faa27a2cee458d23bbc53e967fad19eff91fdecdf687899fc1` |
| `Vice11/src/polybook.c` | `4ddf13ca39976d151ae44f94e81c55d323476b709517c77410631388b4b43a8a` |
| `Vice11/src/validate.c` | `27ccae3461a075baf8e4732bef204a78a469658ad5dbd02e86890da8267d7541` |
| `Vice11/src/search.c` | `6439ff8994ad61e2d301dc78cc6f876332463101b527b6dfbc22d4f8b7433408` |
| `Vice11/src/tinycthread.c` | `bf67d7e2416267e0ff362633fc61bfd1f6e0bbce3b33e17b33efcc89cd9ea0d6` |
| `Vice11/src/io.c` | `90e7a85b9953f842aa61044256a42469441d741083dcee3318b17e01f15f53f2` |
| `Vice11/src/pvtable.c` | `4bb78780f47e1ffacc012b61ecce3f283c756ae0c9d2e94f87d995ba4843069c` |
| `Vice11/src/init.c` | `109b8af338f580e83f3c4382de90828ae47afa73034221c40fed0dff001e035c` |
| `Vice11/src/makefile` | `896885c2ea000664ae964c40ea8538ea0570280e22ecb10eb97d167a2635bd4c` |

`vice.c`, `uci.c`, `misc.c` and `makefile` were read completely, and the parts of `polybook.c` and `validate.c` that open
files. The other files that are compiled were searched for includes, file access, program starts, network calls,
environment variables and inline assembly, and were not read line by line.

## Not read

`ReadMe_html/`, the book `performance.bin`, the license and `.gitignore`. No command uses them.

## What was found

- Build command: `gcc -include stdlib.h -O2 -Wall -Wextra -pthread -o vice Vice11/src/attack.c Vice11/src/bitboards.c Vice11/src/board.c Vice11/src/data.c Vice11/src/evaluate.c Vice11/src/hashkeys.c Vice11/src/init.c Vice11/src/io.c Vice11/src/makemove.c Vice11/src/misc.c Vice11/src/movegen.c Vice11/src/perft.c Vice11/src/polybook.c Vice11/src/polykeys.c Vice11/src/pvtable.c Vice11/src/search.c Vice11/src/tinycthread.c Vice11/src/uci.c Vice11/src/validate.c Vice11/src/vice.c`. Run command: `./vice`.
- Standard headers, POSIX threads and time. No program is started, no network used, no environment variable read, and there
  is no inline assembly and no code that runs during the build.
- It opens files only for reading: `performance.bin` at the start (`polybook.c`), which is not there, and `lct2.epd` or
  `mirror.epd` for test commands (`validate.c`) that the driver does not send.
- A long line or position can overrun fixed buffers or tables. These are faults, not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
