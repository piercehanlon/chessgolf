# Safety record: SjaakII

Source key: `http://www.eglebbk.dds.nl/program/download/sjaakii-1.4.1-src.tar.gz`
SHA-256 of the saved copy: `acd4e76b3f31d19fe83d39a8eb652b11c47b189ff5f9dc4daaeea631dde492d1`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build commands in `sjaakii.engine` compile or include. It was made by reading and
searching them. Nothing from the archive was built or run before it was written. CMake is not run.

## Read in part and searched

Read: the start of `main` with its command line, configuration and UCI setup, the `go` command, the commands that open
files or start a program, the writing of the configuration file, and every line that the patterns below matched. The rest was
only searched.

| File | SHA-256 |
| --- | --- |
| `include/aligned_malloc.h` | `43dfad8ff8f1820f9bb0e2473e23e780d17b12c6dbeee383ea3fea2486979bbd` |
| `include/ansi.h` | `d7864fd7cac59ffc242712314472d2adb3bdc5b82574010e7086fec770cf8da6` |
| `include/assert.h` | `300b443d49c4a0b1410e4107590d34538245645dde9f2eef1317ce66abd4e063` |
| `include/betza_string.h` | `dab1c93fd1c5f0001a2d16aaa521180dd7862ede48c1f9c7c5ae0cb297b146df` |
| `include/bitboard.h` | `a1224e4316b4900bbab65c912834e17899c89ac668219bc19749a045d66dff15` |
| `include/bits128.h` | `f8940aa55d43cbefbfa5bd417148464636952783db89a52b65a701ee8c112d78` |
| `include/bits32.h` | `7671437f730101cbe5297bf6ae98ff32acf24e641c630ee9a9f3f377df388c4d` |
| `include/bits64.h` | `b0809c956654d231475765cbb3ba5caa8a6c9fcdb2ef384afdb66b2cd068f8bf` |
| `include/bits.h` | `41ae848725d9ba7696df04b9085fa2faa963fa2df71057f431216fab6138e783` |
| `include/board.h` | `0d71c909b144ed5c31afc163426584be7ea11fe548c45620eacf3b0a74079c75` |
| `include/board_rules.h` | `cc81633d6ad854ba53d2b94ff2b9424af76fbdc0a1a9816ac1c78da0dca913f9` |
| `include/bool.h` | `da24686a18f69aedc565061a64ab40250e28a331f2d55cb60ba9b65fb817a199` |
| `include/cfgpath.h` | `ff2c04a6fe56173752fcd58fdf00e2398cc115dc9e75b701f6d22fd136031888` |
| `include/chase.h` | `46601ee95e9de1d881d322daac9798a3743a77ce9464e3f95f34514ac7f1c6ce` |
| `include/compilerdef.h` | `3c222c302dbe7a175ca50607ad184bec329741b14be38df29e4c19a7252c9efb` |
| `include/evalhash.h` | `ba8f2561652c5a4dc7ef8c844ee03f35351874f3f7c96fa6c11fbe24f4645be3` |
| `include/eval_param.h` | `eed3225ecd4203d0ccada6484ebafbbaf7fd1b9ed5037cc94ef8209670801183` |
| `include/eval_types.h` | `5c15717692d09323eca137c2467c3e21514e0db5b03e6888a4cd2d27820e0a59` |
| `include/evaluate.h` | `aa3393ac42881464bd36398631996d6ccbe1b813590dff6870965e7a1ac03a75` |
| `include/fen.h` | `d6fe069e156d55fd56387599debb8830eb022c7c413f26b387042d1da63744cb` |
| `include/game.h` | `3a3670b2eb4c1642266394c62f44191393aa686b165aa695c882f2024ae24965` |
| `include/genrand.h` | `cbca4530afda130079d9e1af5b62124ba2f63f9cabe9438b00e33bacf01e5ef6` |
| `include/hashkey.h` | `8fc58f09a87a4d351df89d45fa49fbb7d3fae5fb069d28e666910464c4551672` |
| `include/hashtable.h` | `0213d3555e2942f3f98a6084561caa70a5b8752091ef80e489737e47099a0cd0` |
| `include/history.h` | `e317f406bbe0708348f405230b40c248a41c7ac3a16ea4c8f896dff4633b1598` |
| `include/keypressed.h` | `c342157dfa5ef703ff10dc57ccfe748a764fb1be6fc0a1117036841f16c2ce4f` |
| `include/killer.h` | `4ca2ae7711b7f96b4331016ab63d4255476588c78cfc9869b298c2d354cb21ab` |
| `include/mate.h` | `840eb2c53cae3d3445083d64967862eb86e89fbd3e216a6f7882f5c326118421` |
| `include/moveflag.h` | `56d964456fa04ecbfa20032b65862fcf7c5931ac3ba3bfcddc6bf8e227fb1711` |
| `include/movegen.h` | `d43850a8a8ee71d8c7ffa2343a0fab6ba4fa9e3a09968ee57ecd56b4fe1ea61a` |
| `include/move.h` | `ac5f5d91268c0bdfa5e3d878502f91fc185a889ad8678bf118c7c285d4addf0d` |
| `include/movelist.h` | `2134db187664732ddb091e383f04b585dd362a8359452b4ab76b4a1ca152d0a0` |
| `include/movestring.h` | `0870da16fd59a7f93d265fcce0a9ba80fcb8e335985929d27d30ef635c9f5f25` |
| `include/piece_rules.h` | `46295b91f58f85dc016f78f2150f5ef87ec3599a7f281a7298cb242dc1bc1ec8` |
| `include/pieces.h` | `a98624e327dd4fcbc2d5dd0936017761c82dd6c78f028af85fd44976bfd8c5bf` |
| `include/piece_types.h` | `5f7a0e5e6c449d8a13c237cc07f6c3ccc60eb63213d16d9b9e995680028d88cd` |
| `include/prefetch.h` | `5e0228f27a1b0d34d410439285441d32b3bfcef4fc4744467fbd67007d36961b` |
| `include/pst.h` | `3cfc9ad7e0e65e3271067a4765cfde7c00ecfece689b34189eb24f43d4081008` |
| `include/san.h` | `4c052481e23c3981c9eb1b4a5c2496d41698915f559dd658fa0080d53e4af1c6` |
| `include/score.h` | `286a653deb36e1bc64acf3607d74d5a5f0980e8727d4a2007b039ec55ea8f7fb` |
| `include/search.h` | `901ee1f48b820c1ea085ae5026bb9d8daf0d3d82c6fc738d3ad8059b9ca3f646` |
| `include/see.h` | `546e9f33374050f23d5ff02b87d7b1b25ce941f997d95a0404782fde8e6d9d14` |
| `include/sjaak.h` | `09572a90ae0576686d2471b7251933d69e8d7ace746c75d2c589a88fc1595b54` |
| `include/softexp.h` | `4c770e4a05736ff492be6c934eef7c29c1de816962e4d690832e79fa43f482d5` |
| `include/squares.h` | `0942ab51282ca796402bcbfd57ffa9adea064c20f391e84f0aeee7026e8d3d9c` |
| `include/test_suite.h` | `8b43923a20aab895741521f2eb0d8b323fb9fe7476b78f2b91d68897c0ccae0a` |
| `include/timer.h` | `5288379574ac9b230346fe06ed72397616bb998500564852ecdf94c84f46a9b5` |
| `include/variants.h` | `8ebe50526ea81a7e944c65b933ff9799bf9be49c5ed6f8f6d478719875ec6a51` |
| `include/xstring.h` | `04115a691c39ee69e4919a5dae27a9a2b35cac43cc72082b64eca2c06d0a8d4d` |
| `src/eval/pst.cc` | `028e1a5fa469438b8d08ee8058bdfcc4fe7025a8dead995d24ecc821433b5cf5` |
| `src/hash/evalhash.c` | `2de9a04c2c5041a61ce41fd3a6f5ee3d4ce7f1d2e6432ac9c80ef56661f8f9ea` |
| `src/hash/hashkey.c` | `9962fc3eb1e8af9a2b33ca495aec81629c8ea6359443cc96471ce4b64af8381e` |
| `src/hash/hashtable.c` | `03683fbfa055106b8eb1d1ee5306360324c9a18100ec482f345a5c019c3e3629` |
| `src/misc/aligned_malloc.c` | `7a1214bcd8cba40154eda680ea9a9cde9698ff45658c8e0b1d6a1c42befe9871` |
| `src/misc/ansi.c` | `8e062adb6a9ab32da3523adc87f2178df354632338073844d7ea456489e0899a` |
| `src/misc/cfgpath.c` | `51e4a128e6ed5622bebd8af802dfe934e8c7b4a93983e4ef683ee34858006711` |
| `src/misc/genrand.c` | `906caed60e9c6369d38def8a5466f451d896db6108099f0f5cb6c8aac43dfa67` |
| `src/misc/keypressed.c` | `6670113918e3ba5fa7895efa6b7f44d255c3bc9cdbb9f0f01c647598bf6f0548` |
| `src/misc/snprintf.c` | `d73b1a48c2a61aceb9788644d17bd1292b12e37a4783020d25cbbf298e14f7e0` |
| `src/misc/softexp.c` | `2915a41722d1cdfe7cedec75096fc53a99d5319d76379f7b09587c0afdd1404d` |
| `src/rules/game.cc` | `5c8d196d187ec10ee3abbf7d71251f0fc22d485e6e12166a7f30764326a3bc5d` |
| `src/rules/move.cc` | `7e3832df3d6af2b9e0fc65ef4a35073a915f6352d6a17141ebb9eb1bb1203174` |
| `src/rules/san.cc` | `398d0bb0c84b411f5ea5ff37b685d0be6ddc0aaec0fc3888e4d9e9baf8222a32` |
| `src/rules/squares.cc` | `34139021aecf9de4ff7d97f7b38c2ee3e59d0b7c20ea9026abc8dbd84cca31f7` |
| `src/timer/timer.c` | `4fabc20f8fe70f2f350fa7612663af9806e35860b03787ae6d0112ce1b2ac74e` |
| `src/xboard.cc` | `0027965c021f6cf08cddd1e17709ee27f9015a037be1a988582d141a3edc2803` |

## Search patterns

`fopen`, `fstream`, `system(`, `popen`, `exec`, `fork(`, `socket`, `getenv`, `unlink`, `remove(`, `mkdir`, `rename(`, `asm`,
`__attribute`, `#pragma`, `readline`, `setenv`, `pipe(`, `pipe2(`, `dup2`, `freopen`, `open(`, `CreateProcess`.

## What was found

- Build commands: one `gcc` call for the C files and one `g++` call. Run command: `./sjaakii -uci`.
- Files: at the start the program reads its settings file below `XDG_CONFIG_HOME` or `HOME`, and makes that folder if it is
  missing (`src/misc/cfgpath.c`); at the end it writes the file. Settings, options of the command line and typed commands can
  name further files to read, and a log file to write. The driver gives none of these.
- A program can be started: `src/xboard.cc` passes a typed line that starts with `!` to `system()`, only while the program
  shows its prompt. With `-uci` it shows none, and the driver sends only protocol commands.
- No network is used. The only assembly-like text is compiler attributes. No code runs during the build.
- Memory faults are possible from long or wrong input. These are faults, not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
