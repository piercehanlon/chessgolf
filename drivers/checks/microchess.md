# Safety record: Microchess (KIM-1, serial version)

Source key: `https://www.benlo.com/files/Microchess6502.txt`
Saved copy: `web/www.benlo.com/files__Microchess6502.txt`
SHA-256 of the saved copy: `0dd323338f8ed4f233a1f2c9012ef124030b8940fadf04f48c957b695cf81f31`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

This record covers only the file that `microchess.engine` uses. It was made by reading it. Nothing from it was built or
run before.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `Microchess6502.txt` | `0dd323338f8ed4f233a1f2c9012ef124030b8940fadf04f48c957b695cf81f31` |

## What was found

- It is 6502 assembly source. It holds no build commands and no other files are named. It is turned into bytes only by
  our own assembler (`drivers/emulator/asm6502.rs`), which reads the text and writes one binary file.
- The program uses memory and the four registers of a serial chip at `$7F70` to `$7F73`. It has no other hardware.
- One key (`Q`) jumps to `$FF00`, the start of the owner's operating system. No system is there in the emulator.
- The pieces of code that write to memory stay in page zero, the two stacks and the serial chip.
- The emulator gives the program no files, no network and no processes: it has memory, the serial chip and nothing else.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on without end: keep the time limit.

Result: may run
