# Safety record: Meow4k

Source key: `git:https://github.com/HansTibberio/Meow4k`
Saved copy: `github/HansTibberio__Meow4k-b40f66cdd526.tar.gz`
SHA-256 of the saved copy: `e5650d37bd31985a66ed37289e939d62ad829517b74f3c712aa605e6b911ca23`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

This record was made by reading the files. The program had already been assembled and run, outside the sandbox, to try
our helper before the record was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `meow4k.asm` | `5cfc5f9269c18adc9d3ad9b320d94f99ab1d9d851ec2fd14ba036199254b1641` |
| `build.sh` | `ac012888c46fe63bc2ff4552b6ce33339cfab445bf0a40997efd95434dcae332` |
| `README.md` | `db27d4e0b637b54cc845a159d35f3f6bd36bc106f0ddf21e131e835a10b2af76` |

Not read: `LICENSE` (the MIT text) and `.gitignore`. No command uses them.

## What was found

- Build: `nasm -f bin` on the one source file, which makes the program without a linker. `build.sh` also builds a debug
  version, which we do not use.
- The program makes only these system calls: `read`, `write`, `clock_gettime` and `exit`. It opens no file, starts no
  program, uses no network and reads no environment variable. The source has no `%include`, `incbin` or other
  preprocessor line that reads a file or runs something while it is assembled.
- It reads commands from standard input into a 64 KB buffer without checking the length. A longer line writes past it.
  Positions and moves are not checked. These are faults, not hidden behaviour.
- At the end of its input it stops.
- It needs AVX-512 F and BW. Where the processor lacks them, we run it through `drivers/x86-64/avx512run.c`, our own
  helper.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
