# Safety record: STRO4K

Source key: `git:https://github.com/ONE-RANDOM-HUMAN/STRO4K`
Saved copy: `github/ONE-RANDOM-HUMAN__STRO4K-590218bed836.tar.gz`
SHA-256 of the saved copy: `667be1a01a834f8ac6b83d06595987f8227da0d8433ad8f06e11b6d7cba22424`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

This record covers the files that the commands in `stro4k.engine` use, and the author's build scripts. It was made by
reading them.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `stro4k/src/combined.asm` | `0c8f55afce94288b966a0ac318dcdd773b8a125fb59d672b2e76640dcb840cf9` |
| `stro4k/src/common.asm` | `9dffeddf92d863c694254be8684fee7328a3fd6d67238b163bca48316628a206` |
| `stro4k/src/uci.asm` | `1345643d3c3cb6046260f0266324f149e4e1508325d1f458d9f60e12d01a4ae4` |
| `stro4k/src/search.asm` | `b70de11d246aafb7d231516287e4d48eef39530d6573e597b69ed4d8263e1b12` |
| `stro4k/src/game.asm` | `d79c31e75089cc6a3c6020404e0e406010ff16c92d23492287d5350f45fb9287` |
| `stro4k/src/evaluate.asm` | `43ed3083b24aec7c333ba72e7a598ec4a9a73e5669aba70100bb36bb67069278` |
| `stro4k/src/movegen.asm` | `c51207d98fc7c40587e2e1f3f237854f61f7e7bbcbdb09c478024273b15bbdbf` |
| `README.md` | `ff5e84a580db789246f47beca285547bd1ad7eae009e475132797efd81685ea9` |
| `build4k` | `c798ca37e0b4a887a02fe13670711bc2fff4a6db9be87aa7964a41f69ff1c5ae` |
| `build4kdefault` | `493d1ef5755fd7aa7110beec3cf7b07c9b7e3000cccd2158e925706abd6d6230` |
| `unpack.sh` | `f678685284005899994899654149f3dc16a2fa06d83e54f38b6741d29869d4b0` |
| `build4krs/src/main.rs` | `1adbad42caccae08de0896dc7eea65c8b01035da05f41a694d5d263f3114c1bb` |
| `build4krs/Cargo.toml` | `20018a20abd4cbf3e147d3984bddbf8186c27fec08a133ed9090a6b52afb6829` |
| `stro/build.rs` | `96a2451acb653c98e26f92252910f72267e3496a520800f0640a325ca0c943a6` |

Not read: the Rust program in `stro/src/`, which is not built, `logo.png`, `fens.txt`, `game.txt` and `LICENSE`.

## What was found

- Build: `nasm -f elf64` on `combined.asm`, which includes the six other assembly files and nothing else, then `ld`.
  The assembly files run nothing and read no other file while they are assembled.
- The program makes only these system calls: `read`, `write`, `clock_gettime`, `clone` (threads of its own process) and
  `exit`. It opens no file, starts no program, uses no network and reads no environment variable.
- The author's build program `build4krs` must not be run: it fetches a program from the network with `git`, builds it
  with `make` and runs it. `build4k` and `build4kdefault` start that program. `unpack.sh` is the start of the compressed
  4 KB file: it writes the unpacked program into a temporary file and runs it. No command of ours uses any of these.
- At the end of its input the engine does not stop but loops, using one processor, until it is ended. It reads moves
  without checking them; an unknown move is searched for past the end of the move list. A `go` without `wtime` and `winc`
  (or `btime` and `binc`) is never answered. These are faults, not hidden behaviour.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- Endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
