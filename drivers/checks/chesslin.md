# Safety record: ChessLin

Source key: `git:https://github.com/Alex-PaulinePoudade/Chess`
Saved copy: `github/Alex-PaulinePoudade__Chess-8701ebd44540.tar.gz`
Commit: `8701ebd4454091f51b6b4b0dc0c871fe05e281c2`
SHA-256 of the saved copy: `379101592cdb989360f32a0861d2b431731e2e1cbfd2b74783000293c97b1b60`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only what `chesslin.engine` uses. It was made by reading. Nothing from the archive was built or run before.

## Files read

| File | SHA-256 |
| --- | --- |
| `ChessLin.asm` | `ba8d9647afda33f813d2df6ce2456cb2d8d779bd0bc2c53e92f2569191816735` |
| `README.md`, `ChessLin.Phrack.article.txt` | not listed here; text only |

The uuencoded programs in the article were not decoded and are not used.

## Not used

`BootChess.asm` (another engine), the article and the readme.

## What was found

- It is source for fasm with no `include` or `file` directive, so fasm reads no other file.
- It is a DOS .com program. It reads keys with `int 16h`, writes characters with `int 29h`, and uses the floating point unit
  to copy its scores. It writes only to its own segment.
- The emulator gives the program no files, no network and no processes. Any call it does not provide stops it.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder, the tool folders and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on without end: keep the time limit.

Result: may run
