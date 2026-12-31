# Safety record: BootChess

Source key: `git:https://github.com/Alex-PaulinePoudade/Chess`
Saved copy: `github/Alex-PaulinePoudade__Chess-8701ebd44540.tar.gz`
Commit: `8701ebd4454091f51b6b4b0dc0c871fe05e281c2`
SHA-256 of the saved copy: `379101592cdb989360f32a0861d2b431731e2e1cbfd2b74783000293c97b1b60`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

This record covers only the file that `bootchess.engine` uses. It was made by reading. Nothing from the archive was built
or run before.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `BootChess.asm` | `243148f09f2fa4985e5d6cc1d4e3af34436c876edc64a0b9ae19f84b24cc348c` |
| `README.md` | `2ba4951a689a5279d38a6890fb40f81e6af96d56341bd64c9cf62838f3fe2b39` |

## Not used

`ChessLin.asm` and `ChessLin.Phrack.article.txt`, another program.

## What was found

- It is source for fasm. It has no `include` or `file` directive, so fasm reads no other file.
- With its settings as published it is a DOS program. It reads keys with `int 16h`, sets the screen mode and writes text
  with `int 10h` and ends with `int 20h`. It changes one byte of its own code. A comment asks for credit when the file
  is reworked; it is a license wish and nothing to act on.
- The emulator gives the program no files, no network and no processes: it has memory, those three calls, and nothing else. Any
  other call stops it.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder, the tool folders and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on without end: keep the time limit.

Result: may run
