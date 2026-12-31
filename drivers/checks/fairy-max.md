# Safety record: Fairy-Max

Source key: `http://hgm.nubati.net/fairymax.tar.gz`
Saved copy: `web/hgm.nubati.net/fairymax.tar.gz`
SHA-256 of the saved copy: `07fd3b22b988301d338aa2fef630d749c97e9a290a3eb2826f72f4d6f77fe919`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers the files that `fairy-max.engine` compiles and keeps. It was made by reading them. Nothing from the
archive was built or run before it was written.

## Files read

| File | SHA-256 |
| --- | --- |
| `fairymax.c` | `f653c6333fb1f67881d4326138054f7cb5d8be9a7a4a89ef0f5e257fec83482b` |

`fairymax.c` was read completely. `data/fmax.ini` (SHA-256
`973663fda277e677528960c74cd1d4e9ac6a38e34f5df0d34410c667caf443a2`) is data that the program reads with `fscanf`; its
start was read and the rest was not. `Makefile` and `README` were read. `maxqi.c` and the other files were not read and are
neither compiled nor kept.

## What was found

- Build: one `gcc` command on `fairymax.c`. No script of the download runs.
- Standard C headers, `sys/time.h`, `sys/times.h` and `unistd.h`. No program is started, no network is used, no environment
  variable is read and there is no inline assembly.
- Files: it opens the table file for reading only, named on the command line or by the command `option Ini File=`, which the
  driver does not send. It writes no file.
- It ignores the interrupt signal. Long input can overrun fixed buffers, which is a fault and not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folder.
- A crash or endless work: keep the memory, process and time limits.

Result: may run
