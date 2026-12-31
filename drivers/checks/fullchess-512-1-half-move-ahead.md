# Safety record: FullChess-512, 1 half-move ahead

Source key: `git:https://github.com/cuneytinan/FullChess-512`
Saved copy: `github/cuneytinan__FullChess-512-4c0d87bb587a.tar.gz`
Commit: `4c0d87bb587a8d4ceb82bc0a5154b5d29be2d40a`
SHA-256 of the saved copy: `99121f7ffc9d1e97fc2d751a8f2b552632aa90ac4b3b67d8f412e8bfa1749e5b`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the file that `fullchess-512-1-half-move-ahead.engine` uses. It was made by reading. Nothing from the
archive was built or run before.

## Files read

| File | SHA-256 |
| --- | --- |
| `src/fullchess-cpu.asm` | `804582a74f49740a91372254143ca8ee5a20a245fc039b9959ac3b12199ebf95` |
| `README.md` | `e142edb7ae3434ec24dc78438c151dba66962655b75ba31698d504c7de0f4e33` |
| `build.sh` | `5c35590ebfd54f24c2cc2466337eb18eff48137938a99756aead717b1a9324b7` |

The code of the source file was read; many of its comments are in Turkish and were not all read.

## Not used

`src/fullchess.asm` (two players), the built programs in `bin/` and the `.bin` files in the top folder (not copied, not
run), `tools/`, `docs/`, `build.sh`, `test.sh`, `TEST_RESULTS.txt`.

## What was found

- It is source for nasm. It has no `%include` or `incbin`, so nasm reads no other file.
- Built with `-Dboot` it is a boot sector. It reads keys with `int 16h` and writes characters with `int 10h`. It writes only
  to its own pages of memory, its stack and one byte of its own start code. Without `-Dboot` it would use DOS calls.
- The emulator gives the program no files, no network and no processes. Any call it does not provide stops it.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder, the tool folders and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on without end: the program loops for good when it has no move, so keep the time limit.

Result: may run
