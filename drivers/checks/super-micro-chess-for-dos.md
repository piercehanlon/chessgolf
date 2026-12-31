# Safety record: Super Micro Chess for DOS

Source key: `https://downloads.sourceforge.net/project/smmax/smex%20583%20fide.zip`
Saved copy: `web/downloads.sourceforge.net/project__smmax__smex_583_fide.zip`
SHA-256 of the saved copy: `f73ca6fdfc56cc10b7b5a145140c277150c778c303f4a6a644134df886b9dd4e`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only what `super-micro-chess-for-dos.engine` uses. It was made by reading. Nothing from the archive was built or run before.

## Files read

| File | SHA-256 |
| --- | --- |
| `smex.com` | `a67c7f256a10a7b2c1ddc3d175095a8306e118dc87bb7fe9a07b27efe5d72f9d` |
| `smex.txt` | text only |

There is no source. The program was read as a disassembly made with `ndisasm`.

## What was found

- It is a DOS .com program of 583 bytes. The only software interrupts in its code are `int 10h` (set the screen mode and the cursor) and `int 16h` with AH=00 (read a key).
- It has no `in` or `out` instruction in its code, and no far call or jump.
- It writes to its own segment, moved on by a few hundred bytes for its data, and to the text screen at B800.
- A disassembly of a program this small can be read whole, but bytes that are data could also run as code. The emulator
  gives the program no files, no network and no processes, and any call it does not provide stops it.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder, the tool folders and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on without end: keep the time limit.

Result: may run
