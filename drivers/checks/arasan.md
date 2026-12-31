# Safety record: Arasan

Source key: `git:https://github.com/jdart1/arasan-chess`
SHA-256 of the saved copy: `3daeb39705b0a2556f23827b7e96f96644ac465cb4f1b9bdfcd758ebe671de4d`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build command in `arasan.engine` compiles or includes, and the network. It was made
by reading and searching them. Nothing from the archive was built or run before it was written. The Makefile is not run.

Second saved file: the Fathom table reader, key `git:https://github.com/jdart1/Fathom`,
`github/jdart1__Fathom-c9c6fef0dddc.tar.gz`,
SHA-256 `ba4553045d796f0521a8554ef21bad44b20fd4a7657eb08ff85d17c9f27ff8ac`, which matches `sources.json`. It is put into
`src/syzygy/`. Of it, the files in `src/` are compiled. In `tbprobe.c`, the part that opens and maps table files was read;
all of them and `src/syzygy.cpp` of Arasan were searched.

## Read in part and searched

Read: `main` in `src/arasanx.cpp`, the start-up code, paths and network loading in `src/globals.cpp`, the learn file in
`src/learn.cpp`, the inline assembly of `src/bitutil.h`, and every line that the patterns below matched. The rest was only
searched.

| File | SHA-256 |
| --- | --- |
| `src/arasanx.cpp` | `e1221f7111d8894ad305ff91fd6e158fc05fdfc531fef796040f822487ec16df` |
| `src/attacks.cpp` | `faf6f498365617166f58233781901083bdc070be4147bb767333afba04644ec9` |
| `src/attacks.h` | `dd75c532fd08f02b1a7a7bdb2ca0481d0dc8b2c6d9c3d5213af82c73ff9f354e` |
| `src/bench.cpp` | `601a39f31649d451c56d1b0675bc6c07903dbe5fee7572d9e9374d8f97eb3160` |
| `src/bench.h` | `e8703cc3982eef61d0c84f5c26dd40f3139d90d4852efe53ad037f7da633cd7b` |
| `src/bhash.cpp` | `ebf9e8b7fc66ee75016caf0382f791265390a3eddd99cc7c77b3b15ccc0dc257` |
| `src/bhash.h` | `b42f9f8a5bb651058346d0820df76d20bd3dd20ef14fb79864e3a32f39fedd8a` |
| `src/bitbase.cpp` | `bd7d8d1bc92dd5288a39cf5bb6a9d0cccdd38bf96e3d7a892a1104ab7aad56c5` |
| `src/bitboard.h` | `283234f8071b6116e40be7a0324adbd0c7e411a9971f41c7334d017fc6e478ea` |
| `src/bitprobe.cpp` | `a8ff484fe58f2b3bc0263bf60319cec1185aa7fdc4a55d68056ab10f66771fe0` |
| `src/bitprobe.h` | `ecd0ef02a189d1e44bc84c582ef840cda57109635b0a4670f88899b0ea108d2f` |
| `src/bitutil.cpp` | `f1dfc4bbbd8006e481efab34e86477317a1b66a55901750953f4ecd2394136f1` |
| `src/bitutil.h` | `c3f074862726d83f3921036586e30f4bf4728c42f64b47f93ca61e8aea2970a4` |
| `src/board.cpp` | `6c2cb65cfb004a5e4f319759eb862f527948d7673f81ee14320607ca18ad5988` |
| `src/board.h` | `7a2117c752ca962cad85a31fdc26e19952bd1a5bb4b125337c2637a35ee1ceb4` |
| `src/boardio.cpp` | `7631d7636d66ba25ae0dbd42e2845b8c7b6e8dd0e629a1898fcfbf1acff6b78f` |
| `src/boardio.h` | `d0c764ae0f988b0082b60c662f1fc35887ecc9ae951ebd5ab0909857f1baab61` |
| `src/bookdefs.h` | `ac0e6e6cb83aa182655c9704e12cc7948a5c5ed09c5062056e5656503da2e746` |
| `src/bookread.cpp` | `54977b700f6d395dfa2f5fb1e9f91d177fdb692c324a09253c146c37e0f146d9` |
| `src/bookread.h` | `4a35078c0e315f26384512718e77bd9a42b9117e7b032f92783247f827fba781` |
| `src/bookwrit.cpp` | `b7b556bd93c82d3a6a0c27e278ce731581cd05a0af93f9d3508efaf84771d2d7` |
| `src/bookwrit.h` | `ac6604081752799bfc8013a81084af88ddbd077fed3c0c732e006f484e4ceb2f` |
| `src/calctime.cpp` | `2856f054a635fe3c5c3fd6a288c9fd89d959372db5732cd361b9b57113a35034` |
| `src/calctime.h` | `b08cb935e495982c8d1bec22e57d9643b613f907abb04472a82a1685dcf048de` |
| `src/chess.cpp` | `2ae782fab46820ebed0b5d01675874109b19cd912b3bed880536ca8d35103bc3` |
| `src/chess.h` | `27f3c5403ff57ffe79902f0c02e4c5f804e0219ccc5e83b2e86bfd1bef76bdbd` |
| `src/chessio.cpp` | `c608ee9b28d76c8b979a6ec7745eddde59ffd5d4baa1208463b01690b2a6a485` |
| `src/chessio.h` | `f23649adf17e7a1ecb5053a95c16ae74de512f13784c4cffcd9706ad54bb7236` |
| `src/constant.h` | `2b703de8822ed784d855683745114ec5638b6fff8b9bcef7b25577921e200197` |
| `src/eco.cpp` | `df1ef435058c11fa65ea9ba0695bea0a8efb129186d556828ad2e9f419a059b2` |
| `src/eco.h` | `bba40193adc5a441522cc3f5ba3e4e32a9bcb8496b403d0eb708be445a38208a` |
| `src/epdrec.cpp` | `bb3216c7c1237b5833cf956f7e084f904999dbc20099c72f175c218e5cccb0db` |
| `src/epdrec.h` | `dd7f7f7fa61d0b09b70027945a1282629cee762d3a3969658c7f399498d97939` |
| `src/evaluate.cpp` | `e215eb15d1bc2a6887902717d8049e0e3aa9044c7bbf14188ad4e9c4e15d7920` |
| `src/evaluate.h` | `b84135f7fc88203e02919358c5d8ce189464d41c398fec10d45d92549471e878` |
| `src/globals.cpp` | `f93ebdabd82d50da116ae0d4b6611f867cc7f0f23da2a57f2d33f5e7786462f5` |
| `src/globals.h` | `fb2b8e5b384aa190fe6ee052b640fcb9ead17cf253c924ad061708cb0dfa7cd5` |
| `src/hash.cpp` | `19a091ac83f02b222afdf2ce76f31edf431800c5a308209f87987e76358c8354` |
| `src/hash.h` | `c376886d4c55b1dd1f450187bef85b134cfd9d910498b811cb85f4a3573279b8` |
| `src/input.cpp` | `a699bd2d91c0622f18ed3de5e4f871e6952aa0bedfa6c74219ea3fffcc34de4d` |
| `src/input.h` | `e1c117c883a2a96bad10b8bab49a67f1fb4f1560d69a13e40c2d8d9dc96693e3` |
| `src/learn.cpp` | `b473332be7bda16445bfe11a8e948468f1e22e597ef8516c571d42f2f1a84773` |
| `src/learn.h` | `20f2c19d2b21d9d5a2dc5d0dceefa45535125fe87026987180d123c8675cde99` |
| `src/legal.cpp` | `6033510d250af3c9f28d659cdd27b570486994665e58cea4d7a588ec0c059b30` |
| `src/legal.h` | `235a98c5e1bb45dc1657e1113552e9fe2a5bf39f10534d84ccc3542b5270e89e` |
| `src/material.cpp` | `53ea275579ac93d20ba91205482f2cc8196b11e4c6c46ecfad83801acff08e0b` |
| `src/material.h` | `4a7d0c0a5ad4a77d9d34c84e2858a6ffe497a356fa52f01fdee8550beedc8034` |
| `src/movearr.cpp` | `bd407ec9f148c3867e66e651cdfe88c77df834238078b7c2fa8196acf84c2529` |
| `src/movearr.h` | `cdad35ce8ac368ba06d25b36d8b37c860ccfd03de8c6d9f9a19ef4b30e0e52a2` |
| `src/movegen.cpp` | `146df8ef9b03cc8ee0a0031d405f70072e7abaf2b246d3e154fcb7968801b676` |
| `src/movegen.h` | `02b872b919be43f962e87c6d7b4004c3ec1f40c36d46884e7312bf0b793060d0` |
| `src/nnue/accum.h` | `ca4074ef62d5f396c070044d63a3667edde0f8eb781b9df85b06d4e3e8bafb6c` |
| `src/nnue/features/featuretrans.h` | `10a8094f74285df88bf595a058615a65b9984afe6b73d49c8f4d9f9f7451a44d` |
| `src/nnue/features/featureutil.h` | `6aed1af737554b69d2ef2af56a781f67bc646b675357f0dc73ba4e0420a879a8` |
| `src/nnue/features/ppfeature.cpp` | `57f4770b25a7976f847f4eef535a2595a6e6f34ce03f4cbf56c49c800918e2a9` |
| `src/nnue/features/ppfeature.h` | `b4df737cc523f04ac42302dd77f30eb4353eed3988126a6be63488aa5c3a4c5c` |
| `src/nnue/features/psqfeature.h` | `9cf0331d5435c6b8da54e476c6c0635c0dde9aa217456dce6db047ab7b1dca43` |
| `src/nnue/features/threatfeature.cpp` | `95e68e65ce6689b9da083857e0894a947c26f5b1e13e00707e3d2833468d43a7` |
| `src/nnue/features/threatfeature.h` | `5510739a25f49782aec685a2bb20b11b824d0733f24aa46d7cd4fceed970b366` |
| `src/nnue/features/weightcodec.h` | `66f5a90a8f5112996217b25c776f38e40d75327e671dbed5117c82c3b3d4778e` |
| `src/nnue/layers/crelu.h` | `30ed154840d971977ace69021e48a8e45589c0f0d43e0f606621e8ce91fab03f` |
| `src/nnue/layers/linear.h` | `af43bb5cfe743c7547ba118c6f4a5266844880033c460d088144e0d84e24142d` |
| `src/nnue/layers/pairwisemult.h` | `6c2e8ca8a964d56d4857bb097f6dea0988649574112f1e420025a41a4a95ea17` |
| `src/nnue/layers/sparselinear.h` | `2e77dac86ecc1b53f01a55ea01d364daf8e5554ad2a0bfaf810e9ff299cc32b0` |
| `src/nnue/layers/typed.h` | `e5f28bd3f4eccc859f216af3f06e89006fc834e935664fe091f8cdfeb1b60d5c` |
| `src/nnue/network.h` | `5fdabeca2a2b691a2f80f99fea32fb3c816a5dc9b2a088687aa5973f1ba6e817` |
| `src/nnue/nndefs.h` | `6315ee9170ba4327a207a2238734fa2ed401cb258c2c1ed5d5ae2a553e601d56` |
| `src/nnue/nnparams.h` | `718073166636bc67b4b7cb0196fe7de051065a7b33de9816baabe1ce5163cdc9` |
| `src/nnue/nnue.h` | `d8bc312492ea62ef9c74d0b9d6d894cc9fbab2218e2ad12ba250b87792dcc855` |
| `src/nnue/simddefs.h` | `4f5ed96a95f773bea4cb3052440ae0672d210b29646498e482d56244d4f2c77f` |
| `src/nnue/simd.h` | `2074af2785d057448f954a4703cd0d28e8f130ce5c49c12a8426307e7eda3f79` |
| `src/nnue/util.h` | `e343930f386bc1c97f4ad7a2443327d4f952c3bdb49a19b4e80c8cc58ae09df2` |
| `src/notation.cpp` | `452d5b5e0462cc906960c47cbfb768c4766ceb1f932c3a6148fb59eb8226b1d8` |
| `src/notation.h` | `6ec4b83a7a5aa9cc31fc53bac681d0f2558037c7b1a545fa6f71c48d3c492cbc` |
| `src/options.cpp` | `f9741095632ddc036c945d60b8f41a0922d569b23c6bdf16ecc3952aebdc9e1d` |
| `src/options.h` | `c903c496614b89fa16263cc47721ad7b0db1f88665321a1029ddb8a0f4ab69f9` |
| `src/protocol.cpp` | `b6597b5c53a6ddac1d35a79513831a90209b78579315d9f8c4230761f874d6b6` |
| `src/protocol.h` | `36b7cac15957a238674cefd644ddc5e72bc525fb49b69523a833eaa47171f937` |
| `src/scoring.cpp` | `08681c5732ae14f1553ada5241cf94d449ed51304c134186c04181c2fd8c1278` |
| `src/scoring.h` | `edeb552ec47d6b5e15d8728bb31077f3d0bb435f939d425b2407a4cb82c7d07b` |
| `src/searchc.cpp` | `2320feb3fd2e6bc456dc379755090e75f832e87a36852fdaee324ecba0579971` |
| `src/searchc.h` | `445828f8ddbed4972806e244a6b27848e71d71f2c6c19bbdb2a0ba28d52127a3` |
| `src/search.cpp` | `69e6e30bcc2565b565b4bb701834acb7a427c7b295fe76465e6b20219aa06547` |
| `src/search.h` | `10ee48a3d995544425c259e20464759379cba71d5dc3f23bf20dde4437464849` |
| `src/see.cpp` | `c30811d06efdff38e37f2069b6b8e63f8a59dd8d3aa2a2a494505aca97d6a059` |
| `src/see.h` | `a8d3c0a46b233057203492106f6b34bb000266e99ddff0836bee0b29570faf16` |
| `src/stats.cpp` | `c7fd15e23ac069213dfeb78643ba7941c1b70ca1d0f1c881f15820d83e3bd835` |
| `src/stats.h` | `b8898b4a26dfde0f20a1e342933906e8189fcd6d4d70dd79dd8033d8527c214e` |
| `src/stdendian.h` | `e5b8187eec89ef83e731ea92be8ca0df4b533d8d21075fc4e2c86b4b00d7b7c3` |
| `src/syzygy.h` | `04b6d0336fc82426afa06de959c3d8294ed7a3ca68a81c6361e9ec684eea7c56` |
| `src/tester.cpp` | `f53512c5917ff27df1a8e20db659c705dc27306eff4289cdbe6e0805e229633e` |
| `src/tester.h` | `b09543a7a2adb9ffa742044daf57e1cb0d923b7905cd0f67b9d1759c222dcb7c` |
| `src/threadc.cpp` | `ce7b54820763ee03938f9672ec299351419891dd6e03db8cc695e1222c496bcb` |
| `src/threadc.h` | `dfc7dc7661adbaf24f366a9fe3b4c38e16a424faade9bfcd5c4afb06893ae076` |
| `src/threadp.cpp` | `91056fd17f7fe26be0d79b4e4c7e0cc53bf3af8ba6cd18daf77adde85ea3ed5e` |
| `src/threadp.h` | `d8db51f081ca908ebbf72838dc0da8cf3b9e58dc559ceb2bbe749080626b441d` |
| `src/trace.h` | `763f292313676b6b0cfa549d79bfbbed4237b5e21c327ed790047fec84bfafe8` |
| `src/tunable.h` | `1d42b657cb657b1d51c327a5649a44765ce2ff086f8f9ae428e68560a0037b77` |
| `src/types.h` | `5d78d69739695c13750aa47e124cb19aec93a4f252a9a309d90008b505297adc` |

| `src/syzygy.cpp` | `047518d1753c8b607fd84840af1b4e64dc6653571902b771d1719bb4e66742b6` |
| `src/syzygy/src/stdendian.h` | `e5b8187eec89ef83e731ea92be8ca0df4b533d8d21075fc4e2c86b4b00d7b7c3` |
| `src/syzygy/src/tbchess.c` | `119f19fa8714686798ca7be011e5b234f99c93aec751e9492f2664757d6c029d` |
| `src/syzygy/src/tbconfig.h` | `69fe1821b471164bd759cf46c486d55b7fa727e348a5ee306b18d19537ac3a03` |
| `src/syzygy/src/tbprobe.c` | `7ed0cc80626271342bfe413d6c421756b6851f977a064461f5f555e1b598df35` |
| `src/syzygy/src/tbprobe.h` | `dc7808dc58c2a1af921a612f94041b917dfac94d3215a76a2b2b0c53c94ea561` |

## Data

| File | SHA-256 |
| --- | --- |
| `network/arasanv11-20261205.nnue` | `8c0299586f84a3366cbc7e1dd302fcc4faa9f3b238cee3aa5651f6e25400c635` |

## Search patterns

`fopen`, `fstream`, `system(`, `popen`, `exec`, `fork(`, `socket`, `getenv`, `unlink`, `remove(`, `mkdir`, `rename(`, `asm`,
`__attribute`, `#pragma`, `.incbin`, `setenv`, `dup2`, `freopen`, `open(`, `shm_open`, `mmap`, `dlopen`, `readlink`.

## What was found

- Build command: one `g++` call. Run command: `./arasanx`.
- Inline assembly: two bit-scan instructions in `src/bitutil.h`.
- Files: the program finds its own folder with `/proc/self/exe` and reads the network there, and an opening book if the
  file is there; we do not copy one. It reads `HOME` to place a learn file and may append to it. Typed commands and
  settings can name other files to read or write; the driver sends none of them.
- The table reader opens and maps table files only when a table folder is set, which the driver does not do.
- It raises its own stack limit. It ignores SIGINT.
- No program is started and no network used.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
