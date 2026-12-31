# Safety record: Toledo Atomchess Reloaded

Source key: `git:https://github.com/nanochess/Toledo-Atomchess`
Saved copy: `github/nanochess__Toledo-Atomchess-6b2cbcc91969.tar.gz`
Commit: `6b2cbcc91969c7f44273e6bf4edab68b7f7eb6f7`
SHA-256 of the saved copy: `80b6668e4670940e520a22c8a00b4082a9c36732a0001e12afac3ca1688bd916`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the file that `toledo-atomchess-reloaded.engine` uses. It was made by reading. Nothing from the
archive was built or run before.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `toledo_atomchess_reloaded.asm` | `fdb450d56035ad3eb43b21b90a57515c7a1e613cc73f3af96a6e854409cfabf7` |
| `readme.txt` | `9e4311f3518b150da0e7331323464e582f19062601d7b1375aacaf1e8903abeb` |
| `Makefile` | `3c0750748b687669f9390f0192da497d9c29e1006b4e8f40dce3234f3e28bae9` |

## Not used

`toledo_atomchess.asm` (another program), `toledo_atomchess_bootos.img` (not copied, not run) and `.gitignore`. The
`Makefile` is not run.

## What was found

- It is source for nasm. It has no `%include` or `incbin`, so nasm reads no other file.
- Built with `com_file` set to 1 it is a DOS .com program. It reads keys with `int 16h`, writes characters with `int 10h`
  and reads the timer port `40h`. It writes only to its board, its variables and its stack in its own segment. The boot
  version would also read the disk with `int 13h`.
- The emulator gives the program no files, no network and no processes. Any call it does not provide stops it.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder, the tool folders and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on without end: keep the time limit.

Result: may run
