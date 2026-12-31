# Safety record: TSCP

Source key: `https://www.tckerrigan.com/Chess/TSCP/tscp181.zip`
Saved copy: `web/www.tckerrigan.com/Chess__TSCP__tscp181.zip`
SHA-256 of the saved copy: `4b72c74fa56169710149639061e7cb0e0dd60a10b6658b4927e244af9fa90145`
This matches the checksum listed in `sources.json`.
Date: 2026-12-28

This record covers only the files that the commands in `tscp.engine` use. It was made by reading them. Nothing from the archive was built or run.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `board.c` | `3b4c4e57650c429de16194551e8900fc83c4fad672187499a7e54522f6e20687` |
| `book.c` | `6782cecc41b69948c18b9b50dfb1296a1227490e1cd87421b2a7d68ae67adcae` |
| `data.c` | `b23695479ab5b02c9fa844ac7342140f2974a0f1015935999625fdd9eaaf50dd` |
| `eval.c` | `45d632e5f383e2ec522b0a932ee4fa21410791f0b75b2211bec483c8567d6d8d` |
| `main.c` | `fd1d9ae1b84530c49a27c1e063951a870c7f794b0173da2017771c356e5a8cc4` |
| `search.c` | `829b698c46f5edc726d3fb6eefcb80f607e14f819923e17c3820da7de23a1958` |
| `data.h` | `ae1259e3bc81cfb8f721b65321364e96812e2ff20b35f28c1b77d370bee99bd0` |
| `defs.h` | `78a147d5614ed58860bc8d27d0c9456ace8682713ce5888de9c5ff1d639acc19` |
| `protos.h` | `456e85d65077aa28fcf9a95e26f1b5f64a4b06ad4d84c1adab4284239ad89ca5` |
| `book.txt` | `729a8c604891cc7960eaa0e727e6dabc3c08f1cba80b9db867f219c07dc49b07` |

## Only searched

File names here are inside the archive's one folder, `tscp181/`. `readme.txt` was also read, and `tscp181.exe` was not examined. The `.exe` is a prebuilt Windows program. No command uses it, and it must not be run.

The build also reads the headers of the system's C library and compiler, which are not part of the archive.

## What was found

- Build command: `gcc -O2 -std=gnu89 -o tscp board.c book.c data.c eval.c main.c search.c`. Run command: `./tscp`.
- No network use, no other programs started and no environment variables. No inline assembly and no code that runs during the build.
- `book.c` line 29 opens `book.txt` in the working folder for reading. It is the only file the program opens, and it writes none. `book.txt` holds only lists of moves.
- `main.c` line 26 reads the clock with the old `ftime` function. `book.c` line 28 seeds random numbers from the clock.
- Memory faults are possible. `defs.h` line 15 and `board.c` line 414: the game history holds 400 half-moves and is not checked, so a longer game writes past its end. `main.c` line 77: before the `xboard` command, a word longer than 255 characters overruns its buffer. These are faults in old code, not hidden behaviour.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- A crash or wrong behaviour in a very long game: keep the engine inside the sandbox and treat a crash as a fault of the engine.
- Running out of memory or processor time: keep the memory, process and time limits.

Result: may run
