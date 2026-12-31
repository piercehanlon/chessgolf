# Safety record: Fruit

Source key: `https://deb.debian.org/debian/pool/main/f/fruit/fruit_2.1.dfsg.orig.tar.gz`
Saved copy: `web/deb.debian.org/debian__pool__main__f__fruit__fruit_2.1.dfsg.orig.tar.gz`
SHA-256 of the saved copy: `9bf6364a15f697ed8f79757e9f0f4e149987ba33693e3b79f2a210a26b9edcc3`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build command in `fruit.engine` compiles or includes. It was made by reading and
searching them. Nothing from the archive was built or run before it was written.

## Files read completely

Comment-only and empty lines were not read.

| File | SHA-256 |
| --- | --- |
| `src/main.cpp` | `e59179b57e5d1ad076b60a71564b44f1dcc1849bcb3ee5628b11028412942417` |
| `src/option.cpp` | `b253449c45ff109178d4f0d5babe6b5e5cd382f0523bbbda79dc7da84afb2799` |
| `src/book.cpp` | `9c163894fcde5b18c960496299c00508521fe4f8d75f7bb5209ca239e1e2182f` |
| `src/posix.cpp` | `efb12cb3be1ce3bf749608f27d366fe80c1c4a4e6ce0595f1451e0e354d9e88c` |
| `src/protocol.cpp` | `f914c6700434c6483c6863346133c76043509b9be1d31175474b6f89d6bba5f0` |
| `src/util.cpp` | `92b3a8433456e971d35f8cdac37fec4c5a9305705df5e21690b50c393f02716b` |
| `src/util.h` | `da193fe7c055709dd67c32c24c35a6a77b8c1eecb9d54debe1cc4d59283ef9c0` |
| `src/Makefile` | `4242d7462a7f70e3245ca8da2ab8e3cba44312f5a30b5c7e5cee73071af41a8c` |

## Only searched

These hold the board, move generation, search, evaluation and the hash tables.

| File | SHA-256 |
| --- | --- |
| `src/attack.cpp` | `d7eb9175c5d7c65daca20b5a6b1b3ac7e907a6035101579d5e8b6f76626a30db` |
| `src/attack.h` | `1b13669d48a864578bc288cc942a9cac670b3a347e5137898f3c22964b05f9ed` |
| `src/board.cpp` | `6bbd7f6fe138c2480edd4dcb654473e01ed0f893d94b55b545b448f7461db77e` |
| `src/board.h` | `b52188f9f5cb13da6032dcc18b9a576c8a0c248d2efed5c63d49de08661b6664` |
| `src/book.h` | `d83265add0fd959f15deb3336116503b7e037591d1e658fcfa5417eae9b41bd2` |
| `src/colour.h` | `50a66b944545e03da010132596509514a3cc984b7d39d0b45bc11fd6bde40240` |
| `src/eval.cpp` | `0a8fee8e9058eaa5e6cd550daa2572ec87ad15ea7a7110b5c3a6729c51d8c95a` |
| `src/eval.h` | `a3d00a8812575bd54c0a0576b83378b686963540b76f5fffe6016c7ad949ccf6` |
| `src/fen.cpp` | `b211d202dd9c8ee817d9607bd08ad50e3d5d29de461367dc0354a0323c103947` |
| `src/fen.h` | `4fe8c7f3af8bd69ecac921c3193d14c3fa0df7a9c7dc505e73c439808492a957` |
| `src/hash.cpp` | `5d124232a3659839a2940e15720bfb886dc4883636f314dc4b5ee9effb3f2abc` |
| `src/hash.h` | `d84899d689f9bad48ef0d835bc7666c5eeba45d1462c5ffc1557f2286d18313f` |
| `src/list.cpp` | `9844cab864a1143744c65059522c7153b7b59361ffac2c60cd595939aad5dd69` |
| `src/list.h` | `5dcde6be0b165a18c58b9ea15ca35e1cc6292917e785dc865bdfb83fe691a835` |
| `src/material.cpp` | `4a7ce9a4aae214f2612300770f9c3cb5442e2b7c4ef28c4d98c334ec5b8bdf75` |
| `src/material.h` | `694c703716fe8e637e653aa1af116ca1a06a3ee0def9b5ea62f69d44ed536054` |
| `src/move.cpp` | `f00f2cc03e1755c3247cbea835b5dd16964e0b01a373acb0aee6001cb39ba18e` |
| `src/move.h` | `a417ffd3e8b58b1870cb66c3c99f67a6acfd3eabeef90c978a466733c10780f7` |
| `src/move_check.cpp` | `a8f7d9a05b137f09f4526739c1141f01385ae6ed4d28c405dadf6323c165334b` |
| `src/move_check.h` | `f6117b34a9186542bdad0e8ef5aeb06701937fd81c156c85f59705eea9e3fe2c` |
| `src/move_do.cpp` | `a445a4668945c0a802c73ad78b22e1a984e0e6b87f5a36e616b7585799d2ecc8` |
| `src/move_do.h` | `cc53b3f0082ff32a5d5cd63115173971292519804d6aea6b7c8d28425474d228` |
| `src/move_evasion.cpp` | `77f011ab3decb4a2f6edcfe6b36c40fd031046e6b920036a48ea624f6c2253ee` |
| `src/move_evasion.h` | `fa89ccf69abadfc09e84b47493032c743d38d527abd2f1ccc6714d0f60f8e32b` |
| `src/move_gen.cpp` | `f080078354e4e260205a2309f44786a1190fa7dea16f1412306b8f006f52f4a3` |
| `src/move_gen.h` | `2e84c5251ca90b292a78d6fb1ae5c5782cc328e76808da085f94dd3e53b331a3` |
| `src/move_legal.cpp` | `77b5814ca1283361e60db6a896040074f604aa8948c5b171b7a3c369da363194` |
| `src/move_legal.h` | `6e18935c6f2ac06f4590a80b9576c2494ef8cbb4753f7bf6632dbfb41d6261d2` |
| `src/option.h` | `e16b8c0e9097e54d142e5f0849795c9e99844e9905a442623564ae070188eb82` |
| `src/pawn.cpp` | `7b01486b85c226a37eb0fe2d9691c1faebdd6016ae8cf09cf893ac4c23253536` |
| `src/pawn.h` | `6155c1cca516f48201d57b9fe2567eec0b775459bd6eedb81439e0896dad772b` |
| `src/piece.cpp` | `b5b125dcfacf36541d12afa5f8a78c34131a467d7ef297f2dc69f2541ebadefc` |
| `src/piece.h` | `34c82268c34141b798ef27db2392a6ed128cebf4cd269e3c231d69b9d4ef7684` |
| `src/posix.h` | `cfebd947cbe0983cfdb8cd27fc06a35afe3e6f4b5a27032a4ebab029cfab1edd` |
| `src/protocol.h` | `266d7f97b091997b8ce95a8b6d872e94f0948e607cc28c9b935dcc0814d162e8` |
| `src/pst.cpp` | `d4100d54339239ff7fe34f59f87457e9fcf5b011755264ee24fb237d3eb82634` |
| `src/pst.h` | `6d6d7ef7a5b32f60de8e3a99fc411296b4acd14ec22022843c025b06222eec29` |
| `src/pv.cpp` | `eb4e3caa49cd18d47af1d2255a3e2a19c0220acce2a80f97814515b5ca4cd365` |
| `src/pv.h` | `1d401ede1f8eff91d67464c73f765c305125d7aabefc0169eb0c7427988bc10e` |
| `src/random.cpp` | `eb5b74eb5f91c3738458650a855254e431768a4dfdafb848fc5065a95f2e0d44` |
| `src/random.h` | `bd247ba237cd523ebb275eb0bb74323386b223258505ddd232798adbf796a1e7` |
| `src/recog.cpp` | `0753a219cf9d90ccc7d6d09debf234e9b584351fc099d209d995d76438f789ab` |
| `src/recog.h` | `82bbcd304b0f74eb51af2b56064288859d4274641f646e433fdfa53b2809e00b` |
| `src/search.cpp` | `775c5e259dc8d9d6e5d345dbd54db8ec955e14f8c5c6a0729fb3259be64f9ec6` |
| `src/search.h` | `873be8844915fb3cc5c4e070ae32085cb5ca8c9356a0cceacebab203bf3c64bf` |
| `src/search_full.cpp` | `1c399487f60c14273d8dad2a434d62ae5f472748235df1dcc3e2c55ffdfe0180` |
| `src/search_full.h` | `16690d842375fa4196253f794da8c793f63505c4e0730981adcaec5fdbad6109` |
| `src/see.cpp` | `095e80ea9bab6b8008a021861d6ebfcb449802b52f8cc314b9d05aa5dcab0106` |
| `src/see.h` | `70b5a24b98ffaf7e241728517448637d3b998792269bcbecc4afbb90fbea8be4` |
| `src/sort.cpp` | `738bef9dd9e44afedf09757f9fd16f1d73449950ffc3afaff64c5f447ea9c8ef` |
| `src/sort.h` | `2a3d71ccfdc66dfdb0ab3ee3cbd8f833354a9b95d20fc5dd086bd0848c0379ad` |
| `src/square.cpp` | `3fa57de1478777e80a9a1813068b466936c049b6083ca287b59ea4aff23eb4af` |
| `src/square.h` | `6a339704e9ad4c587e603694c4f62fea8eb4efe5580dbb13ba37f40351a7a320` |
| `src/trans.cpp` | `a339998ff3908b02773d883b07cf02c8a7890af8edc3913462ace4dd60e529c2` |
| `src/trans.h` | `6f971e99d2984945afd45dbb9dbdbacab2861e6f39adcb3021be4983473a4498` |
| `src/value.cpp` | `da466d0ffe42ca472a0786469bef775b5d29e5decc50f354e03f0ca14851d9e9` |
| `src/value.h` | `920f9cbc3ed6397eb012865312ee9cb77da5d625ca95a2389cabce8190cf506d` |
| `src/vector.cpp` | `3e204beacb0bf0215e3db51f0c1da3fc2e8ed0d854f4b6736e040df7604251bc` |
| `src/vector.h` | `4b9094b75c47aa4880f936439878405b5aee3a73aba50bc1eb37e32e399865d7` |

## Not read

`readme.txt` except its start, `technical_10.txt`, `copying.txt` and `book_small.bin`. The Makefile is not run.

## Search patterns

Searched in all files of `src/`: `fopen`, `fstream`, `system(`, `popen`, `exec`, `fork(`, `socket`, `getenv`, `unlink`,
`remove(`, `asm`, `__attribute`, `#pragma`, `__builtin`. The matches are the `fopen` of `book.cpp` and functions whose names
end in `remove`.

## What was found

- Build command: one `g++` call on the source files. Run command: `./engine`.
- One file may be opened, for reading only: the opening book named by `BookFile`, `book_small.bin`, in the engine's folder.
  We do not copy it there. The driver sends no other name.
- No program is started, no network used and no environment variable read. No inline assembly and no code that runs during
  the build.
- It reads commands from standard input and writes to standard output, asks with `select` whether input is waiting, and reads
  the clock and its own processor time.
- Memory faults are possible: long input lines and wrong moves are checked by asserts only, which are off. These are faults,
  not hidden behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
