# Safety record: AttoChess

Source key: `git:https://github.com/Nicholas-afk/AttoChess`
Saved copy: `github/Nicholas-afk__AttoChess-451342817528.tar.gz`
Commit: `451342817528265088332bf53bd2666b31886b25`
SHA-256 of the saved copy: `236c785cee086c9413598a365dca2002237586a5d926bdc3a315f64290516637`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only what `attochess.engine` uses. It was made by reading. Nothing from the archive was built or run before.

## Files read

| File | SHA-256 |
| --- | --- |
| `AttoChess.asm` | `f35cd48d7621ff73ec1013d17e9b216bf5564e47efd43691cc6a35dd1c15e5bc` |
| `README.md`, `dosbox.conf` | not listed here; text only |

## Not used

`ATTOCHES.COM` (only compared with what the build makes), `AttoChess.lst`, `AttoChess.ndisasm`, `tools/`, `proof/`,
`legacy/`. None of them was read for this record, except that their names were seen.

## What was found

- It is source for nasm with no `%include` or `incbin`, so nasm reads no other file.
- It is a DOS .com program. It uses `int 21h` with AH=01 (read a key) and `int 29h` (write a character), and no other call.
  It writes only to its own segment and stack. On an empty start square it loops on purpose.
- The emulator gives the program no files, no network and no processes. Any call it does not provide stops it.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder, the tool folders and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on without end: keep the time limit.

Result: may run
