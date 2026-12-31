# Safety record: Super Micro Chess for ZX81

Source key: `https://downloads.sourceforge.net/project/smmax/SuperMicro-FIDE-ZX81-1K.zip`
Saved copy: `web/downloads.sourceforge.net/project__smmax__SuperMicro-FIDE-ZX81-1K.zip`
SHA-256 of the saved copy: `d33fc285a0e8e995264cc7ff0fd872279ec3de0bd9bfd2225423e40ed1179dbb`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

This record covers only the file that `super-micro-chess-zx81.engine` uses. It was made by reading. Nothing from the
archive was run before.

## Files in the archive

| File | SHA-256 |
| --- | --- |
| `smfide1k-README.txt` | `a109605b013ec41f30d31eb2520ec056782bc0ef2bd742f7316e5f0453ac750f` |
| `strong-and-slow/smfide1k-flexi.p` | `e68bf5f7eedee08c130761e604fd3f5658f216036e1b59984653e9230b195187` |
| `strong-and-slow/smfide1k-zxblack.p` | `ab008cd9125b68aa36f208aa1df126ce84bde33b65f512acf54f0e0424fc9ce5` |
| `strong-and-slow/smfide1k-zxwhite.p` | `a2d753ed6417be422533d95889ecbc145ad76ded8d070175895f5164a1b75c47` |
| `base-and-fast/smfide1k-flexi.p` | `f61d988a013adff0f2109cab4d177ae86166043eb8157eba8af999fe6df2c60c` |
| `base-and-fast/smfide1k-zxblack.p` | `5a5a577c29849bedabc5b3b2fe3da82e750021da6bd3c34f83c038afb75de499` |
| `base-and-fast/smfide1k-zxwhite.p` | `2b9022a819f15465272992266687a020cef8d80679088873c8a6a2a16a86bfca` |

The README was read completely. `strong-and-slow/smfide1k-flexi.p`, the file in use, was disassembled and read for its
entry, its keyboard, its calls and its instructions; the search itself was not followed line by line. The other tapes
were only listed. The picture `smfide1k-keys.jpg` is not used.

## What was found

- It is a ZX81 tape of Z80 machine code, started by `RAND USR` at `$4009`. It sets its own stack at `$4400`.
- It reads the last key at `$4025` and port `$FE`, and calls the ROM at `$0207` and `$02E7`, which switch the display.
- It uses the undocumented halves of IX and IY.
- It is machine code, so the protection does not rest on reading it. It runs only inside our Z80 emulator, which gives it
  memory, a keyboard and a picture: no files, no network and no processes. Anything else stops it.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on without end: keep the time limit.

Result: may run
