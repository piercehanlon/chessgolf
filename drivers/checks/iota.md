# Safety record: iota

Source key: `git:https://github.com/DanielWhite94/iota`
Saved copy: `github/DanielWhite94__iota-e8d2370f5434.tar.gz`
SHA-256 of the saved copy: `c36ef88a9324685f15d1f65538835ae57b2b74286d73b93e30458d01f277a728`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the file that the build command in `iota.engine` compiles. It was made by reading it. Nothing from
the archive was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `iota.c` | `e2c2de83857e120bdf600f42cb83603054843b1c130c2ca8cb20b1781df7e55b` |
| `Makefile` | `429308b0e7156d72c6e4bc8eaa8c75bd310075afae3c9e7c71b2bb9b4fa7e0c0` |
| `README.md` | `c4e87bb497a4b4c14cde30f320846088382f9484123983df8005a1f2e2d5e6a7` |

## Not read

`.gitignore`.

## What was found

- Build command: `gcc -O3 -std=gnu89 -static -o iota iota.c`. Run command: `./iota`.
- The file includes no header. It calls only `strncmp`, `strtok`, `gets`, `fflush`, `puts` and `printf`.
- No file is opened, no program started, no network used and no environment variable read. No inline assembly and no code
  that runs during the build.
- `gets` reads into a buffer of 99999 bytes without a check, so a longer line writes past its end. A malformed position can
  also index past the board. With no header
  included, returned addresses are cut to 32 bits, which crashes a program placed at a high address. These are faults, not
  hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
