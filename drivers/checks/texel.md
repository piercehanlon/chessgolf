# Safety record: Texel

Source key: `git:https://github.com/peterosterlund2/texel`
SHA-256 of the saved copy: `4133c0ea1bc81f6ed4b117f7dea06cc0f01412d8ad1273a79aa2184c44d8b9bb`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build commands in `texel.engine` compile or include, and the network. It was made
by reading and searching them. Nothing from the archive was built or run before it was written. CMake and `build.sh` are not run.

## Read in part and searched

Read: `main` in `app/texel/texel.cpp`, the logger, the tree sampler, the book and table options, the inline assembly of
`nn/incbin.h`, and every line that the patterns below matched. The rest was only searched.

| File | SHA-256 |
| --- | --- |
| `app/texel/enginecontrol.cpp` | `8c26d42e123a63a03d47f12eb39d99a3eef100335607a31a6ba8a7d2947cd840` |
| `app/texel/enginecontrol.hpp` | `0a34d64e7af47577d95ab8a8ac13975b6c69ef131c2a2187fbaeec2f62daf049` |
| `app/texel/searchparams.hpp` | `79dddd8d9b6f86f6c03c8578dd0cf2163b4590619f56cd5a5ba0400a5fbb0a83` |
| `app/texel/texel.cpp` | `be80e179d6e8779d74b206c982bce45d1d4b1f94634f14ace44fc66071326b61` |
| `app/texel/tuigame.cpp` | `de62a74f1d60222592451d593ccb5e40643b3b41918b9bf4f8016c7bb4290867` |
| `app/texel/tuigame.hpp` | `4c8a404440acda8469b299c6c695be6c019a00268660207ffef8bc223699a508` |
| `app/texel/uciprotocol.cpp` | `ccaccb5137908d6f65c0df914870a65fcb570c4df106555be7338050a9bc174c` |
| `app/texel/uciprotocol.hpp` | `50c61a7cac60a88bd3f531e42e5eb54c391a39526b6b4ffa6a3b8ac284e430f4` |
| `lib/texellib/binfile.hpp` | `4118ed3226d526797c98a9e6730a3a079139c294f09e5896413a8cbc7c0d1059` |
| `lib/texellib/bitBoard.cpp` | `5a15f6efd3d04344b1aa511833398d76159f9e8999be984e6db989aa2aa9f0dc` |
| `lib/texellib/bitBoard.hpp` | `6069c2f26048c56c5ea23d9066be7284624d028cbceb7744b5027ac0b0214cfa` |
| `lib/texellib/book/book.cpp` | `b3983f1fb08baf4f18f5a9645f5190ab818d96ee1c2f4f44a5f6537b8f082723` |
| `lib/texellib/book/book.hpp` | `84c5eabfddc727ca9ee3c4d9d97c553b75a9fd6b7cc08acbca2821a6c0d7cfd3` |
| `lib/texellib/book/polyglot.cpp` | `6d2d936b5d62ee7781fa34d5b45474dec3c0dd34594edf8177e9ffe54b7822cd` |
| `lib/texellib/book/polyglot.hpp` | `94eeb225b523028b94699d66351701a82e16e74a1d69db1457fdc9ff5ef718c1` |
| `lib/texellib/chessError.hpp` | `ee8594b2e9f980078431797ec18c0ec1b47fbe0d426a9d3cf0168e6182bea1cf` |
| `lib/texellib/computerPlayer.cpp` | `6542d55dd56574a53257c9c2458b92a357d443dd5dd39b29e1c346cbdaad6e1a` |
| `lib/texellib/computerPlayer.hpp` | `84467ec9154ba05a50df7dba66f9810a7c28037fad33db1d49f0e6bacfb4b66e` |
| `lib/texellib/constants.hpp` | `b831cfcccdcd98f2a5a5f1e73939a78f76dc839061f061bcbc9d730d0077d6ef` |
| `lib/texellib/debug/logger.cpp` | `dcad3e7c292f1e1efc0d5f5568fb1f656726ed0416a73e14662e64b6d330d122` |
| `lib/texellib/debug/logger.hpp` | `5c5881ae5b788f8d942b4175e9ccc97d84685b2963d7bcab294ce6f35c44d261` |
| `lib/texellib/debug/searchTreeSampler.cpp` | `a2b9f9280250708b277ef74de33ab02f167e19e68988e17c086314f81437a800` |
| `lib/texellib/debug/searchTreeSampler.hpp` | `27e41e163e841671221f25b846a4726626aef59f5400ddbca2cc139f6ee6a72a` |
| `lib/texellib/debug/treeLogger.cpp` | `722499dac64f2911a957c9183d1ccedafe8dc6cc3242e8dd1736e829b09da09c` |
| `lib/texellib/debug/treeLogger.hpp` | `a2039a1e2fa6307a9bcfdda180dc05db38705b41ccf9980a046e6d7f1f24f1d6` |
| `lib/texellib/endGameEval.cpp` | `37d1d8c3432dc5bcf4b40eb0f9d7f18b6cc5ea4134a20b838ae7ea4a85dd6fe8` |
| `lib/texellib/endGameEval.hpp` | `034f247deffde2a237d54d30219ce60b954b88b461e90c3ef9595f644b6f9a93` |
| `lib/texellib/evaluate.cpp` | `8176331524e5366ad06e5c93c14b9b4caa60aced050d07607286cb6367cb3719` |
| `lib/texellib/evaluate.hpp` | `a559ac6865af89d178000836c7301a2d63d98a72b8142116795eaead0150fadc` |
| `lib/texellib/game.cpp` | `884072d7bcbacf5ec436def64aaa615311723553e401eb9b257a7fb542eccae8` |
| `lib/texellib/game.hpp` | `9edb0882726eb4361729a77e3f7ec1a892167f91d6bab41985dc85239e350ae3` |
| `lib/texellib/history.cpp` | `f13a2f82bc3ce04958cacd33c0bb3767075e375c40c669f309cbc5715207ea4b` |
| `lib/texellib/history.hpp` | `8ae7ea7b61439c4cd9cf79cd585807df56c14f3a18cdee6d7af6bcf47dba22c2` |
| `lib/texellib/humanPlayer.cpp` | `f57313242d7ecd0f810408e6c59e5e668a90f98a0cfdc14d027561ba3aa650a8` |
| `lib/texellib/humanPlayer.hpp` | `7420cc736892419c1316fdfd5e0cace8163fb396f5270c6f5a09c2951a91a01e` |
| `lib/texellib/hw/alignedAlloc.hpp` | `98a6a797777a0e1e0ff88c290002f4ca6f6fc9621014422e763e9ab42e7514ba` |
| `lib/texellib/hw/cluster.cpp` | `2099e17d7591f1b5fd8b5d637e87b7215d95460df5e729a348183ac90b60cea8` |
| `lib/texellib/hw/cluster.hpp` | `138cca8838a2d39437822990514b72fee402ea0e38ace4299f59b82f8d5c281f` |
| `lib/texellib/hw/clustertt.cpp` | `30e8e32ba2b05bf386f5747de3fbfae2de0073a606f0d8350ab1601a6a20cd84` |
| `lib/texellib/hw/clustertt.hpp` | `1a358b0165bd6b82660aa95a02ee5e20d2b4d4946d384e1d771a9f91613f0d5e` |
| `lib/texellib/hw/largePageAlloc.cpp` | `08dc390a6bf3cf48378130f53e8170c1ddab7fee72f44369e14398f8f3b30075` |
| `lib/texellib/hw/largePageAlloc.hpp` | `44043e60e6345a4657a5dad91b9174a7f7f8e017df13800148c121aa72b85bb0` |
| `lib/texellib/hw/numa.cpp` | `424a4be72f20ee7a7569cb73dda4c30aa772c51e4f89e3a06860743e4805cd42` |
| `lib/texellib/hw/numa.hpp` | `f43572d2ff68c670b15f48139d2143e914ae514344b28922f7ceed890a2890eb` |
| `lib/texellib/hw/parallel.cpp` | `30101f03e032fa5f142ce06442e8a8a4510cdde902ab5068a86c13d41917c23a` |
| `lib/texellib/hw/parallel.hpp` | `a014f91c20d19328dcf50eef78e68e8d6b0a70ab855deb73200ef8390d25b8ab` |
| `lib/texellib/killerTable.cpp` | `810ec75c79a516128d2da52aa8af1ce0151cd3a6e109c6bb5ca35cbcd3dec2a9` |
| `lib/texellib/killerTable.hpp` | `2345e385f5d38d4f74def361c65a50d0e372d41a6c82300143a368198ddedc86` |
| `lib/texellib/material.cpp` | `d514c1dbfe6d670eb414f4040e04cec0d1f71dbb234b76c906b5d9d4a04979aa` |
| `lib/texellib/material.hpp` | `97e9d43203cb62372b6ff32279170980c8e1a72ac106d5add944a7228d27d43e` |
| `lib/texellib/move.cpp` | `e3e03bfa9143b7fdff52d991643389097c22b52da5dd55f4f1afbacd2ca22b8e` |
| `lib/texellib/moveGen.cpp` | `a33e8d81ac4b1e1cacfaa633deab5024b790fa55b23296bb91cd9f244ec68f35` |
| `lib/texellib/moveGen.hpp` | `fd7cfe352bdefd51613040ceaec3ce1ec0a3122414bee4dff630bc1e29f63ae8` |
| `lib/texellib/move.hpp` | `746f5fbd1e0e9db9c75d4df36701cb877997e7435943a7638f72e244c159f88d` |
| `lib/texellib/nn/incbin.h` | `6fdc4967c1bd55604874891adf9b234e311542ff24c19c2274fcac713ddd1377` |
| `lib/texellib/nn/nneval.cpp` | `86b0cbf66dbc005b8a8ef34e57ce53f04851515d01b701ef9b950197f989753e` |
| `lib/texellib/nn/nneval.hpp` | `8800d17dbe4b0fd7e7abd651cc66eedfeff0bb0790d834f18af70429ca05884d` |
| `lib/texellib/nn/nntypes.cpp` | `b2a6fb868ec6c2c3653a41f666b1f4c8934e53b833b214d861501e964f2fff33` |
| `lib/texellib/nn/nntypes.hpp` | `692e8b62e3041f1244c885f250eaeb2923eca1e71d7a1043cce226599a9393dd` |
| `lib/texellib/nn/vectorop.hpp` | `10a20ada5bb67bdfd6c1cf12769cd1bef3eb8eb0778cf80be9c2b58f0739c939` |
| `lib/texellib/parameters.cpp` | `bc1ffedbdafcb96a288b378b8d5ad9fec4e44f69a8b73adbf9671432d8cfba2b` |
| `lib/texellib/parameters.hpp` | `4ef0efcbbbda05639960abfe95c29037a7a66d75cc87d72a21175bb9432f5afb` |
| `lib/texellib/piece.cpp` | `c3449d7491d3b4fa17356ee0bb9663086ed902ef068938f96c020ed9f470b169` |
| `lib/texellib/piece.hpp` | `48f3e927f1532147b5453a010a33f0815b0572d34c7acdede5dba3ebe9828a36` |
| `lib/texellib/player.hpp` | `74eb1395f416f47e1697fd359a3ed83c74456412d349b299b3f3433c3106b354` |
| `lib/texellib/position.cpp` | `542f059f9393b7fae88de3af40f1b9217be250a38b86491f971ed99a4325b555` |
| `lib/texellib/position.hpp` | `fb32849f0329052e9879040499f0cba19794d90559a1c324e0abe6cff1d940d8` |
| `lib/texellib/search.cpp` | `f37ccc5368ab74e9bb736c14d47edf7c6dde897227027d4582e6561da3c7ccd3` |
| `lib/texellib/search.hpp` | `d1665378d2c739774eb702ff7899ae9f9f19cc69670d31dc421977be85af32ea` |
| `lib/texellib/searchUtil.hpp` | `7cb0e3580f85155b2c08867b55e4e37de0eb9220bd705aa72d782e939c9cf427` |
| `lib/texellib/square.hpp` | `360ad26b3e77a61197d8ad2e0901698f210c01d00cf2da6d0ced071fec4b5c18` |
| `lib/texellib/tb/gtb/compression/lzma/Alloc.c` | `48dfee686e1b419ab9eb04e9335b587bff86f48766372c8729a9248ac750a6b5` |
| `lib/texellib/tb/gtb/compression/lzma/Alloc.h` | `61dd0ecadb47f5bcf159c9c875143bcaaa0d3e531bbddd8c52dda5ae391ad088` |
| `lib/texellib/tb/gtb/compression/lzma/Bra86.c` | `598aef9561c19a3374f48828aab8271d30c2ada5d4c13ea50e4c503a70aff238` |
| `lib/texellib/tb/gtb/compression/lzma/Bra.h` | `e305eeb38dd670ef0a1fbfe71f64b8b10ca3d910e7a4910f25fdc5b18a28822f` |
| `lib/texellib/tb/gtb/compression/lzma/LzFind.c` | `262426da005c475fc4f943abd6595a8f4224d25722b4967f0f7029ba9861e63f` |
| `lib/texellib/tb/gtb/compression/lzma/LzFind.h` | `c9d937d36375a3d5b62f14cb3b9b5890a16e70a8cd97d91d8d74067af3fa90a1` |
| `lib/texellib/tb/gtb/compression/lzma/LzHash.h` | `5db5e69e586d04a6c82509b8b54604b8b777b6bbeeb44dbb073fdd332d2d466a` |
| `lib/texellib/tb/gtb/compression/lzma/Lzma86Dec.c` | `b7b60efe100287db8f121eb5d0a2f9e94b99bb2e5466f9b61c65a275e39546d8` |
| `lib/texellib/tb/gtb/compression/lzma/Lzma86Dec.h` | `93695e614cfb7cc173fcdd96f4671ff54b33f42e082132df24b45726854db88e` |
| `lib/texellib/tb/gtb/compression/lzma/Lzma86Enc.c` | `4e3b1241c70efa542c9a84124d4daba9cc98c5c38b742741c537f285e04792b2` |
| `lib/texellib/tb/gtb/compression/lzma/Lzma86Enc.h` | `71af2adbe64cd8a9c963b8572c8e91e891c874be09b38f7838a37c3448d34f50` |
| `lib/texellib/tb/gtb/compression/lzma/LzmaDec.c` | `aeee48f98c0920c8cf6b8cd575d35f40a77c12fc5c177bc7b88c0246aa4f6f43` |
| `lib/texellib/tb/gtb/compression/lzma/LzmaDec.h` | `d66b12d5d9bea0405c8c1a73ebb83199bfa76b6b83238554d21ff8f908327e9d` |
| `lib/texellib/tb/gtb/compression/lzma/LzmaEnc.c` | `83af5dc9d7022023b831233367c981904daaa5a8416000a6fa07763e10048aa8` |
| `lib/texellib/tb/gtb/compression/lzma/LzmaEnc.h` | `d1087c4193a6982114c13d67a04f7c3bbcd396ca7a9af636cdca2b7f81a49fa4` |
| `lib/texellib/tb/gtb/compression/lzma/Types.h` | `bb4b04d1800e6184450cb2d2738601ff285812bef782fa8895350f04dc8098c0` |
| `lib/texellib/tb/gtb/compression/wrap.c` | `6f3a520194981e54599f1651b316a595e725ccac55bae1b63fcced923a6e2995` |
| `lib/texellib/tb/gtb/compression/wrap.h` | `cac19b43eda24544f555523be1fe86ed67e1344f1603e1a86673e91b91a035bc` |
| `lib/texellib/tb/gtb/gtb-att.c` | `b2848e7a7d43f17e7892832ccbaa6f42ba9daca216290c5cf7a0f052f496ccad` |
| `lib/texellib/tb/gtb/gtb-att.h` | `9578adbc711357debc4e34c501fa83c262751c67ab18f6fd7226824d28b8508a` |
| `lib/texellib/tb/gtb/gtb-dec.c` | `d602249b3af7f6d4d7039149e967466f6e6ac8fe7febde6ba18d7f09c036769d` |
| `lib/texellib/tb/gtb/gtb-dec.h` | `f9f340c0ab62010335504d346e507b7bb0792fc7b3e117940a807d30e9297852` |
| `lib/texellib/tb/gtb/gtb-probe.c` | `82b865fdac7a90867926aa40054ee5348ce3c342cd2ea04d82a132c770580b7d` |
| `lib/texellib/tb/gtb/gtb-probe.h` | `c789d72a1e279f78fce17a4614491f01465155e6bd965e364a1f41fdc926bcab` |
| `lib/texellib/tb/gtb/gtb-types.h` | `566c0fc503308eab246eb7d7b0c5ebe569eb82526d8e617acb8e098116494f63` |
| `lib/texellib/tb/gtb/sysport/sysport.c` | `19525cbd0568e710d6ad8b388d8472c901b2b504a26cb6f018def44c12e6378b` |
| `lib/texellib/tb/gtb/sysport/sysport.h` | `3a3ad903ef4850926189a4afd871fb5decd7b563bba20fc39cf226bbc8fa4509` |
| `lib/texellib/tb/kpkTable.cpp` | `d8101f8884ed3162693cd229d73e4359da2d71247f4ba178146c4218b10f50a1` |
| `lib/texellib/tb/krkpTable.cpp` | `69f3698d033796fe3400c23e4a29d04fc4f36244c05392a3b7368b0eac04a468` |
| `lib/texellib/tb/krpkrTable.cpp` | `2eda863a10a8929929c3c596aea94b01cb77f4daed75056768372a8293253e58` |
| `lib/texellib/tb/syzygy/rtb-core.hpp` | `7d07a2a66ba868c2c40bdcaa656ea0b20f129e3a6ad156221da94ecb49a88e9e` |
| `lib/texellib/tb/syzygy/rtb-core-impl.hpp` | `8b5b88672f934ec56b21c570b5f9ff504a9d640c8375a448491ed017bd916478` |
| `lib/texellib/tb/syzygy/rtb-probe.cpp` | `0202f1d9b020a74f48e8bc13a011b89a80e3934d7261569ea60cd43687af9460` |
| `lib/texellib/tb/syzygy/rtb-probe.hpp` | `cdb1a72b2ed019a95cd914fe2f25922ce1a3a7a154dc26c4dd53ee36e9f6fd52` |
| `lib/texellib/tb/tbgen.cpp` | `0cda2f57c5345ddfa22cf7d1e98c9b527a94ea5168208b506d2d03f70f0149c4` |
| `lib/texellib/tb/tbgen.hpp` | `2a995e9d69320f3919080313f3971802d90992374037ee120d2922b34f953ef5` |
| `lib/texellib/tb/tbprobe.cpp` | `21373ff6437119ebc50e6adc1b558f96037536fbe11198b80877567bbabbbaf8` |
| `lib/texellib/tb/tbprobe.hpp` | `8f377a4fb1583a9ee405beab09c45fd678ad306ed1bfb1a5a1156770542a02fb` |
| `lib/texellib/textio.cpp` | `04221aea32f127264de277580ac196fbe6f83b6f47de22ef3b83530e222ee29e` |
| `lib/texellib/textio.hpp` | `2aa00a9d9536b291e8955afb681b844ba85268884b48a01e5448d07ac15a63fa` |
| `lib/texellib/threadpool.hpp` | `606da83550dce1c89ed36d2a0bf762df64cbb15a103f8cdb58d0567b28670fe9` |
| `lib/texellib/transpositionTable.cpp` | `a5851a7dee4c9691ebf802c0996b88699f5910f559dacd76c18413f74fde611d` |
| `lib/texellib/transpositionTable.hpp` | `b191a6037cc3e07dc84709d00e75ba90458fe16ea361d7b7600afbf0a4f2d6ff` |
| `lib/texellib/undoInfo.hpp` | `c49d2ed187bd701c0f516c8b58ed170a62f88fc826ddc56698e04911735e9ac5` |
| `lib/texellib/util/random.cpp` | `7ad4690d8fa6ef9bc7d838ab8ccdd04351b964077c3265cd8c8563a9df90231f` |
| `lib/texellib/util/random.hpp` | `92c659980f96ab6563e3b931a7c0a8ea847d4da32508aa3a184f7f73467ee6d4` |
| `lib/texellib/util/timeUtil.cpp` | `b63e9a217973ba09457df9c98cd6cf218ac7996a02db57d95c3461dc66a904ed` |
| `lib/texellib/util/timeUtil.hpp` | `5e99c077dbc29347b39164f774c535a36cc5f949a05d40f27bd338c5e46af41f` |
| `lib/texellib/util/util.cpp` | `3bacc06b104adce76b7229c7c45d93cf3e9d49e5651b0b6862f52ebe994df3da` |
| `lib/texellib/util/util.hpp` | `4d14a6c22d463fe4b2c8219cae51c7316e38d19c20006013107be65ac377d452` |
| `lib/texellib/nn/nndata.cpp.in` | `a8d121fd33a88b420446e01016368cdadabda4f42c71f813f1161c7e49e5dde8` |

## Data

| File | SHA-256 |
| --- | --- |
| `nndata.tbin.compr` | `4015448629d5ad028b1b64ea7b6da94f116a07109421307a09449c892a754a51` |

## Search patterns

`fopen`, `fstream`, `system(`, `popen`, `exec`, `fork(`, `socket`, `getenv`, `unlink`, `remove(`, `mkdir`, `rename(`, `asm`,
`__attribute`, `#pragma`, `.incbin`, `setenv`, `dup2`, `freopen`, `open(`, `shm_open`, `mmap`, `dlopen`.

## What was found

- Build commands: `printf` writes `nndata.cpp`, then one `gcc` and one `g++` call. Run command: `./texel`.
- Inline assembly: `nn/incbin.h` puts a file into the program with `.incbin`. The only file named is the network,
  `nndata.tbin.compr`.
- Files read at run time: processor lists below `/sys` (`hw/numa.cpp`), and table, book and contempt files whose names an
  option would give. The options are empty or off by default, and the driver sets none of them.
- File writing: a log file and tree logs with fixed paths of the author's machine are in code that is switched off.
- No program is started, no network used and no environment variable read. The cluster code is compiled without MPI.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
