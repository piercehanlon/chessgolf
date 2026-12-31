# Safety record: we4k

Source key: `git:https://github.com/ONE-RANDOM-HUMAN/we4k`
Saved copy: `github/ONE-RANDOM-HUMAN__we4k-352f7378a077.tar.gz`
SHA-256 of the saved copy: `a8a1138219714e1c283cee9b15761c8d2e1b2e0818063d1e8893b903f4d8b363`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record was made by reading the files, before anything was built or run.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `build.zig` | `cf54a823b2c3f2e5cf19c34ae4ff28e7a73ce1ea4bf336a2f562ffb3e224cf7f` |
| `build4k.sh` | `f08f2e96d27bc64a3ddc0f06721840b4936c6a1f0020de1c47b0bc24488b516d` |
| `bdzz.sh` | `4bac421a36689d0255856032bb8989bff1b70a472e8d8b71eef55c166ea92555` |
| `README.md` | `bf981bbc6f2e8e8fa4ff265112e7e495f945cf9d332994b804220c84e3c25f6f` |
| `src/main.zig` | `deea699918a938a486c81da025c6df164a9ace584cc3bbdae709cd7b9fe101d7` |
| `src/search.zig` | `6baf68431fe486b409fc72423edfb46bba6cdf7be3f5d0ffb0a57faefc616a4e` |
| `src/board.zig` | `1909116187431c414c937fe8a36feb9f8be19e5b8d10d5d7a3570c4f9c4199e9` |
| `src/game.zig` | `b94e2343d49c0a8712fcdb188c28404119c849fb16caa085be6a681dd2b835e3` |
| `src/movegen.zig` | `fe9155af2dbf7f409e0ce8e151e9cbad756c955a316a9b04cb3baff9bc6882b8` |
| `src/moveorder.zig` | `2be2a596fa6098f29bd4c19a59d8514bf43592138e5af8c8ba9fe523341da631` |
| `src/tt.zig` | `8854e59a7892b750d76ffd84748964260a155c910724671a5376664f69a8ed00` |
| `src/evaluate.zig` | `81866b5d8058ceb74bf7fe7c8a5c99ea20c787940387a27a499605ed2f2113fd` |
| `src/asm/combined.asm` | `0095e1e1601bf2b5844afb8490992a3e458f934885a3a212fe0fac50ae8fa7e4` |
| `src/asm/common.asm` | `af56e777dd670268d5ea8c2b734896ea6590ecfbd1c177064d43ee72348fdcae` |
| `src/asm/board.asm` | `95831df7aab6ba113923e29c22109f6b3024cc923a51a494887eb2b070f5a8d8` |
| `src/asm/evaluate.asm` | `ff7558c517a0cb22431ab01c298f061c19f2b04104f6b0565af374d7f95c22fa` |
| `src/asm/game.asm` | `9c29e1da8500317d7a5006ba029244e81378709175f3c295a285fd403c79159a` |
| `src/asm/movegen.asm` | `8f0e33eccaa67a5614c0ace8e050ec60bebab5e39095f61bf762effcc9b1c858` |
| `src/asm/moveorder.asm` | `3d7446464e59e76e76e8981fffe7f307eb62c787774bfa5904fab77070a6ca48` |
| `src/asm/search.asm` | `39ef88c1456f854439224fd114667dac7b0dce362046d6444d16001900a62376` |
| `src/asm/uci.asm` | `44be9c40e01cea2fee2a62614bfda45b81dc17e0d66f381b20cbcc2898c71857` |

Not read: `LICENSE` (the GPL text) and `logo.png` (a picture). No build command uses them.

## What was found

- `build.zig` only adds the object file and the Zig root file and runs no other program during the build, except that
  its `run` step would start the engine. The sources have no `@cImport`, `@embedFile`, `%include` of a file outside
  `src/asm`, `incbin` or `%system`.
- `build4k.sh` downloads and builds other programs (`git clone`, `curl`, `make`). **It must not be run.**
- `bdzz.sh` is the head of the packed program: it unpacks itself into a temporary file and runs it. It is not used.
- The program makes these system calls: `read`, `write`, `clock_gettime`, `mmap`, `munmap`, `clone` (three search
  threads) and `exit`. It opens no file, starts no program, uses no network and reads no environment variable. The test
  blocks of the Zig files are not part of the program.
- It reads moves without checking them: a move that it does not find makes it read past its move list. These are
  faults, not hidden behavior.
- It needs AVX2, BMI2 and AES instructions.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
