# Safety record: 1K ZX Chess (ZX81)

Source key: `http://www.zx81stuff.org.uk/zx81/pfiles/0/1kzxchess.1.chessqueen.p`
Saved copy: `web/www.zx81stuff.org.uk/zx81__pfiles__0__1kzxchess.1.chessqueen.p`
SHA-256 of the saved copy: `72865dbfc8484590f45d17edf297cc21a1906d527804f5a20d42e78c0410c930`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

This record covers the file that `1k-zx-chess.engine` uses and two further tapes of the same program. It was made by
reading. Nothing from them was run before.

## Files looked at

| File | SHA-256 |
| --- | --- |
| `1kzxchess.1.chessqueen.p` | `72865dbfc8484590f45d17edf297cc21a1906d527804f5a20d42e78c0410c930` |
| `1kzxchess.2.chessking.p` | `cb48de84aedd6e447ae368122cafb55f6970a7c3def848c5063a7ec62727e7bf` |
| `1kzxchess(artic).a.chessqueen.p` | `3a37bcefd36cbdefdb79502ce375e9c55475eeda6c62cd0f86cd238cf0298d36` |
| `assem.html` (saved page, read only) | `e591b9c5e5450f97d405bc54929829a6fac72b26a6ca6dd82a9d97591c4d4b6a` |
| `index.html` (saved page, read only) | `49391c3518800db5b418ca09578ba4334ca3487cbc38584f793be25f1530b2c1` |
| `chess10large.gif` (saved page, read only) | `7ad1cc90fb6945f1dc025c08a04848e54ab44210c3231381e2e5610cfcced50f` |
| `chess12large.gif` (saved page, read only) | `ecfb4952b74ffaba712963ffc0aeebd9fc841bd3975b5cc72a932c459e156296` |

The tapes are 941 bytes of Z80 machine code and data. They were dumped as bytes and searched for calls and jumps. They
were not taken apart instruction by instruction. The author's listing of the article (`assem.html`, a faulty text scan)
and two of its page scans were read for the meaning of the parts.

## What was found

- Calls to the ZX81 ROM at `$02BB` (keyboard scan), `$07BD` (key to character) and `$0724`.
- `$0724` is no named routine. From counting instructions in the Logan and O'Hara ROM listing it is a small store near
  the end of the BASIC line editor: B, C, E and D to HL, HL-1, HL-2 and HL-3, HL four lower, flags unchanged. It fits
  the program: before the call it sets D from L and HL to `$4040`; afterwards it puts its score at `$403C` and, if the
  move is better, copies the five bytes from `$403C` to `$4041`, where it keeps its best move. Our emulator has its own
  code for this; no ROM is used.
- The file starts its own code with `RAND USR` and the number in its variable `X`.
- It is machine code, so the protection does not rest on reading it. It runs only inside our Z80 emulator, which gives it
  memory, a keyboard and a picture: no files, no network and no processes. A call that the emulator does not provide
  stops it.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on without end: keep the time limit.

Result: may run
