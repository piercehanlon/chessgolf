# Safety record: Toledo Atomchess

Source key: `git:https://github.com/nanochess/Toledo-Atomchess`
Saved copy: `github/nanochess__Toledo-Atomchess-6b2cbcc91969.tar.gz`
Commit: `6b2cbcc91969c7f44273e6bf4edab68b7f7eb6f7`
SHA-256 of the saved copy: `80b6668e4670940e520a22c8a00b4082a9c36732a0001e12afac3ca1688bd916`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

This record covers only the file that `toledo-atomchess.engine` uses. It was made by reading. Nothing from the archive was built
or run before.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `toledo_atomchess.asm` | `f4548c20c3411224fa885bed9e22fb5d70bb452584ef9974a3850a173c6a965a` |
| `readme.txt` | `9e4311f3518b150da0e7331323464e582f19062601d7b1375aacaf1e8903abeb` |
| `Makefile` | `3c0750748b687669f9390f0192da497d9c29e1006b4e8f40dce3234f3e28bae9` |

## Not used

`toledo_atomchess_reloaded.asm` (another program), `toledo_atomchess_bootos.img` (the author's build output, not copied and
not run) and `.gitignore`. The `Makefile` is not run.

## What was found

- It is source for nasm. It has no `%include` or `incbin`, so nasm reads no other file.
- The program is a boot sector. It reads keys with `int 16h`, writes characters with `int 10h` and reads the timer port
  `40h`. It writes only to its own board, its stack and one byte of its own tables.
- The emulator gives the program no files, no network and no processes: it has memory, those two BIOS calls, the timer port, and nothing else. Any
  other call stops it.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder, the tool folders and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on without end: keep the time limit.

Result: may run
