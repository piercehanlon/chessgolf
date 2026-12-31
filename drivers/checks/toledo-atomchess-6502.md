# Safety record: Toledo Atomchess 6502

Source key: `git:https://github.com/nanochess/Atomchess-6502`
Saved copy: `github/nanochess__Atomchess-6502-16a29be2fcc5.tar.gz`
Commit: `16a29be2fcc55a3034c2fb776dac90de011fe31a`
SHA-256 of the saved copy: `db9e522b4ed508d5e7ca9e5043ef7ce0104944bda3230ca4642c0018b271d3ee`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

This record covers only the file that `toledo-atomchess-6502.engine` uses. It was made by reading. Nothing from the
archive was built or run before.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `toledo_atomchess_6502.asm` | `b0bebe7efe83bddcd37fdae4af3e57f38bccd394d1f4f2f06d1ece64f4f75ba7` |
| `readme.txt` | `45d47ac63683de6618b152f0bb7355edd694d69caa5ff9f581f5e5b4b31df377` |

## Not used

`toledo_atomchess_6502.bin` and `toledo_atomchess_6502.lst` are the author's build output. They are not copied and not
run; the binary is only compared with ours after the build. `t.sh`, `generate_url.c`, `keytest.asm` and `.gitignore` are
not used.

## What was found

- It is source for the assembler dasm. It has no `include` or `incbin`, so dasm reads no other file, and `echo` lines
  only print the number of free bytes.
- The program is an Atari VCS cartridge: it uses 128 bytes of memory, the picture and sound registers, the joystick,
  the fire button and the timer.
- The emulator gives the program no files, no network and no processes: it has memory, those registers and nothing else.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder, the dasm folder and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on without end: keep the time limit.

Result: may run
