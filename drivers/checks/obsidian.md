# Safety record: Obsidian

Source key: `git:https://github.com/gab8192/Obsidian`
SHA-256 of the saved copy: `65d68bc5dc6c8a6db5f685cbfb15bff9cf65423f10c573859251d6e19991f26d`
Network key: `https://github.com/gab8192/Obsidian-nets/releases/download/nets/net89perm.bin`
SHA-256 of the network: `b7aba52339040fd65f66b18e8e84a079f8bad19746a1633a65818ccfec358b8f`
Both match the checksums listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build commands in `obsidian.engine` compile or include, and the network. It was
made by reading and searching them. Nothing from the archive was built or run before it was written. The Makefile, which
downloads the network and makes a profile run, is not used.

## Read in part and searched

Read: `main`, the command loop and the `go` command of `src/uci.cpp`, the options, the loading of the network in
`src/nnue.cpp`, and every line that the patterns below matched. The rest was only searched. `src/incbin.h` is the usual
incbin header and was searched for its assembly only.

| File | SHA-256 |
| --- | --- |
| `src/bench.h` | `c318c329b1504e08b9ff99a8e9a7ce6cf5063f0f4bfd9d50e15128d00a3e18f9` |
| `src/bitboard.cpp` | `abe04a00965f3400e792caab8c91700aeecfa0f3b244da82926db1d0fa44bc01` |
| `src/bitboard.h` | `469089bf94987d0ed6ef6a95d133daab47c5a3afc1e4983b1307177cdb0b516e` |
| `src/cuckoo.cpp` | `e97ae7f3df0bac16a9b5efd5b90589e617cb81bb5e2a0e5737af1c4ff8a1bd6e` |
| `src/cuckoo.h` | `aab41cd3e2c18b6a4084948a5bafd31c1ef318cd0ec3019fc68be939800275d3` |
| `src/evaluate.cpp` | `793db93f840ff2111b09aa131a991d6f29adb18468228f5aa2f2265a58d9fe2c` |
| `src/evaluate.h` | `22f6e7c8af4ab0ba52d22282cfb7cb50a18aac735f94a448acd44d64e8b15a84` |
| `src/fathom/src/stdendian.h` | `81e2e90681109eb6bc289915bb93926555c6a94791065bcdf1e0460ef644f4c4` |
| `src/fathom/src/tbchess.c` | `119f19fa8714686798ca7be011e5b234f99c93aec751e9492f2664757d6c029d` |
| `src/fathom/src/tbconfig.h` | `69fe1821b471164bd759cf46c486d55b7fa727e348a5ee306b18d19537ac3a03` |
| `src/fathom/src/tbprobe.c` | `a45f4850e776f2460f0111a1898dcab3a8b09ec6a08ccf0731161549ca20a8e6` |
| `src/fathom/src/tbprobe.h` | `2ae7d1cc4378ae5236961ba9e22d23871bf886e3a9d5077462b8dacb21c8503c` |
| `src/history.h` | `2ee340edc7a9d758bd3e51f9bb8aae7ccf30748c596155fc72e162ed93e26d5b` |
| `src/incbin.h` | `0f2dd87917154badb8837c6ced77a5a39b7434f53b6f6381fe9695e0ab07dfee` |
| `src/main.cpp` | `9d32012d71c9b5d8def52ccc106f0984b55af0f170151b3b43ab231253caa561` |
| `src/move.h` | `dc876ecc9ba45152d6fd6559cbc911bccd4371a0c52042f8aa2d38939ca12553` |
| `src/movegen.cpp` | `9c4c9613478605f2db8cf33c4d6ded21e434683aadc06d9b1b5c4fd6368f2377` |
| `src/movegen.h` | `55e742e94e30bce9c9cabc319f4b9d52b9db9f57751969164ae99a04eaeb594f` |
| `src/movepick.cpp` | `c7e6cd98f28f1b55511b67db2aff1d4ab3d2998aee378b777a18a3348d5e10e6` |
| `src/movepick.h` | `77ad19a856fed40ced4dc5055beadb7d8ba09c069ad80b87827bf718716527b5` |
| `src/nnue.cpp` | `1d4c5aec970d564f26cb6ee81373825637a33609f5d89a2eead7142f8b859ec0` |
| `src/nnue.h` | `faef1618576c7485c51fddc46132b68b73893a643f0831de44b53ec416cc3070` |
| `src/position.cpp` | `dabf3cf923b28505e64e8f8650d93ab140314237b70c678d38a35e86aea70af1` |
| `src/position.h` | `6f0451ad4b778cf1f6d1ce3a04f9828fab222c03d63aea2f58f752d7df750635` |
| `src/search.cpp` | `00a8d8cbf433d415a396ae402fef56f03e4bb065cba54b846f07dfae4e0db0c5` |
| `src/search.h` | `d238f2a0a4a0209f0379696786e0f6e3e984d309fcad5ec6abe0010b60d716e1` |
| `src/simd.h` | `4a32ca09d5f55910aff557045cc77fc378395137bc0f9185dbbd85813b97e84e` |
| `src/threads.cpp` | `8bf7b0e53e858c58cd0b27bed593668a65d56508cdecedb13a6f8acfbe43d7d6` |
| `src/threads.h` | `027af9626c907d36228ae8b1249cf2a6dfccf265922ac653f187a82e37c9c894` |
| `src/timeman.cpp` | `99e10d1faf1fbec3e44ab769e0dec068143058f21682803ab1f8b56bff0e5359` |
| `src/timeman.h` | `944735848de455dcd73d09e55e7e7281366e4964b3199fb3ae46d4f5b2ead235` |
| `src/tt.cpp` | `c43b9dc3149ff4287d8be4ae54df2eca44b49b7bf217030b1c838676dad420c8` |
| `src/tt.h` | `4382a5d7330a28cf7aaa148709d6e9eaf5a6fedeb9ae04974fe7e9eca05c3cba` |
| `src/tuning.cpp` | `4f0776d4db564c31c1bbf8f5e39fb17ce24326cf5f0757f564cdb46ed30b1888` |
| `src/tuning.h` | `236da6231946c6c66b354e2299aaf2de97192e8b6996e926c790ad32c3679076` |
| `src/types.h` | `5cbc57b891786716eecc65d494111027eeb7fa9a9a2e071fd885ec67dfd011f9` |
| `src/uci.cpp` | `83d66c3eac819e6bfcfbc3c5d75c27acbca967bd6e021492cd765eca068192dc` |
| `src/uci.h` | `c694d4bdbd13c54d250d42bfff840cafa0b9ddb163c9b055a2872fe245e2164f` |
| `src/ucioption.cpp` | `18368b434f238941a665252cbf71d12d3416ee41191a0acb009787125b16ebd5` |
| `src/util.h` | `cc64fa37598af3055473dc80a053987c864ceb2e9ceec88934a0678cb728c1c9` |
| `src/zobrist.cpp` | `de3c0e7089d70a8654d57ff38c255cd387d8887fc1336ef41fc6374071a849fd` |
| `src/zobrist.h` | `40d881a0c72a44008db6f6b9954bb7cadf46f2d8862a028b0a1c67aff27a7968` |

## Search patterns

`fopen`, `fstream`, `system(`, `popen`, `exec`, `fork(`, `socket`, `getenv`, `unlink`, `remove(`, `mkdir`, `rename(`, `asm`,
`__attribute`, `#pragma`, `.incbin`, `setenv`, `dup2`, `freopen`, `open(`, `shm_open`, `mmap`, `dlopen`.

## What was found

- Build commands: one `gcc` and one `g++` call. Run command: `./obsidian`.
- Inline assembly: `src/incbin.h` puts a file into the program with `.incbin`. The only file named is the network.
- Files read at run time: table files, only if `SyzygyPath` is set; the driver does not set it.
- No program is started, no network used and no environment variable read. No file is written.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
