# Safety record: Super Micro Chess for DOS, simple rules

Source key: `https://downloads.sourceforge.net/project/smmax/smem%20455.zip`
Saved copy: `web/downloads.sourceforge.net/project__smmax__smem_455.zip`
SHA-256 of the saved copy: `d05e32e7e5173cda04bd2886d208cc673eb80fed05ac404b1319cbde5bb1dc37`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only what `super-micro-chess-for-dos-simple-rules.engine` uses. It was made by reading. Nothing from the archive was built or run before.

## Files read

| File | SHA-256 |
| --- | --- |
| `smem.com` | `f9b0a3641ec484e0f48f9ad7024c66cfabce67e3e5ffaa282839b710250e6e60` |
| `smem.txt` | text only |

There is no source. The program was read as a disassembly made with `ndisasm`.

## What was found

- It is a DOS .com program of 455 bytes. The only software interrupts in its code are `int 10h` (set the screen mode) and `int 21h` with AH=01 (read a key).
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
