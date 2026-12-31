# Safety record: GNU Chess 6

Source key: `https://ftp.gnu.org/gnu/chess/gnuchess-6.3.0.tar.gz`
SHA-256 of the saved copy: `0b37bec2098c2ad695b7443e5d7944dc6dc8284f8d01fcc30bdb94dd033ca23a`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build commands in `gnu-chess-6.engine` compile or include. It was made by reading
and searching them. Nothing from the archive was built or run before it was written. `configure` and the Makefiles are not run.

## Files read completely

Comment-only and empty lines were not read.

| File | SHA-256 |
| --- | --- |
| `src/main.cc` | `1ba85d075da7ad200e4f0aacb5e7c7656b2291e59142b5dbbb2d62430e42e036` |
| `src/components.cc` | `da7964299be1f3a4ac56638b0c7892d7c8aa80512b119d1ca201bfaf17641773` |
| `src/components.h` | `59c10317f70208b44d3da4f337f69a5cbdf5536c2c14554d27fa44acee5887e7` |

## Read in part and searched

Read: the input and output loop of `frontend/engine.cc`, the command handlers and file commands of `frontend/cmd.cc`, the
option and book code of both halves, and every line that the patterns below matched. The rest, which holds the move
generation, search, evaluation, parsers and the scanner written by flex, was only searched.

| File | SHA-256 |
| --- | --- |
| `lib/gettext.h` | `afa4dc2c35818848ce41e0b8cc01ed8f8954fbd703ec398b38c285b2caf5dcab` |
| `src/adapter/adapter.cpp` | `6b3570e23ee823a9972627f047a5cd5ee009d83bb32f34d38096c6e752591b86` |
| `src/adapter/adapter.h` | `e373d6c47e5a340a1adc7506c24f60e69671ef1957153e93ad686f3a607dd714` |
| `src/adapter/attack.cpp` | `8fc4485dcd1d202e2b5bed3b85f3bd19fdbb79b63b03f974b0c4f1e36a453d39` |
| `src/adapter/attack.h` | `148749f96282ceec26acdaed6b98f5acdac8e324dbde2fd7d11deaeb258f5013` |
| `src/adapter/board.cpp` | `3f2de329b332cc14aa75f75049023551cb397fc95f593f7c28c3b0bd38ba6e55` |
| `src/adapter/board.h` | `406f1873e22f12ca93f58108c4dc91de57491d69298370d3d9c23f834f68820b` |
| `src/adapter/book.cpp` | `1e141bc576d2cdc83818e875c98cb0a26a29041bdb427adf41fab3d63dbb7c0c` |
| `src/adapter/book.h` | `6631a7e7e36eb569ceeaac2b9c2dfb71bb2965d4d7fedde0b325b865c9090af0` |
| `src/adapter/book_make.cpp` | `839c25eedd2b54a2a9cd2cb52f10901dbca0f88568a896894b9eddc11292a0d4` |
| `src/adapter/book_make.h` | `a2c483697a49dc3f7e7dd09b14e849626c0f9f04e9f5dd5cdc402ed4f948a96c` |
| `src/adapter/book_merge.cpp` | `f522f35ee789666a1344c02e2d953c1a292ae9fa0cbcf6a5255cee90a1ee180a` |
| `src/adapter/book_merge.h` | `c55db369c6819aab3059376ad9b1bb3f9839f55e0e158742b008addb49ac9f4d` |
| `src/adapter/colour.cpp` | `6ba953f7742bbd31513b17448460cf41e5bd3eef7fca179f6563cfbe76c9d29e` |
| `src/adapter/colour.h` | `765023363417f4b0f37e6952426b5ccd2ca47343e0863be89c50f2d732cfe408` |
| `src/adapter/engine.cpp` | `fcbc7d7fc03a3e0e03e4908897f6a7606d1ad69a2ebc15db07bb3f3e24491e95` |
| `src/adapter/engine.h` | `45c2c29f204fef766d2a9c888bff8091cba1d6e2234cdbc5209d46500b59d45d` |
| `src/adapter/epd.cpp` | `68c5c2390f28042a82670f3a829407a2051384d595215c00b9bff09f31ac8d76` |
| `src/adapter/epd.h` | `7b30595351736793911acb39e24268b219c39eda85712628ce49b6472ff8f9ac` |
| `src/adapter/fen.cpp` | `c790b3406e7f8902f9a99c5ad6bc2c6bb0cdf6fe31bbee71f7ecc94955c37f42` |
| `src/adapter/fen.h` | `fbf043adbe1c9c901b753f03e038fbb9863897fac59c8101516aa4c2863efba2` |
| `src/adapter/game.cpp` | `ce8389fe7c310d3073b69a0c53a2c288d34989104605f66cb7cf16adefffe6bd` |
| `src/adapter/game.h` | `b388ccce606b4e360d492e18b121142e00c5468f098d87217fd5df9b6bae8833` |
| `src/adapter/hash.cpp` | `b196187fa212217be6069d6fb999bac799ecec1ed55500113c97e8b19794cbaa` |
| `src/adapter/hash.h` | `84e1a7c2b69ed7ed31d9206b398de1f832b82236472912ffdd7730549eff2afa` |
| `src/adapter/io.cpp` | `72a81f25c2f44bfdf6d4db9c1b2f05f09f13e0e08fd3d983624ca72045357828` |
| `src/adapter/io.h` | `59cc497e5841cf7fdaf454191c69397bdcf0099bff0bb2e40da6b44eee7a0461` |
| `src/adapter/line.cpp` | `7f853e7b152b1a71ccdf12e8f0d3de8c8dcf730beb78240bc808f0ed23fd5d67` |
| `src/adapter/line.h` | `04ebde9a41c621099967fa6277ec41f9dde430f5e6744e52447cf1decfe00273` |
| `src/adapter/list.cpp` | `ac9bac009c8de2fea956dd419d6e291479e14073e792c0a9c14562651546e21c` |
| `src/adapter/list.h` | `5421a6a78e4722c13fd32badf1a380a7ba2165fbe6739102155472ed44f696fc` |
| `src/adapter/main.cpp` | `93a40e7406cb68465b41304aff39beb25b636fa89e65c0d71364dff3e89a3d3b` |
| `src/adapter/main.h` | `6abf68e78ab7914704b420adc02c408fe847dea7e9b0b3232c1a6b293d587dc1` |
| `src/adapter/move.cpp` | `bf94455e98c4f498f330c72b386368849fda8638ed1cc84422977c64e6f67707` |
| `src/adapter/move.h` | `24f81b9367ed9fd9782ac8a68224910b9a584e4c4e7119868ee687cd46867aae` |
| `src/adapter/move_do.cpp` | `f0d3fc0554426055a9561bbb427de847e06b05666d764eff221927ce1933062a` |
| `src/adapter/move_do.h` | `b3f78b059b5c1016ddbafca06c2e5d7bc81dd133f1fb3defd28ed1016d26eda5` |
| `src/adapter/move_gen.cpp` | `45c0c4fa2ea1374d592dda614d58cb9144df1d466116a534e0d9487d84dd6c07` |
| `src/adapter/move_gen.h` | `d9333a22940607be5bdb1644f4352e24050d467758bf41ef56bfe94b4d0666d6` |
| `src/adapter/move_legal.cpp` | `6c6378a9ef980178697ccd9eb2b2bdd5f17440491d3e98f6f7b4cfe4c3309f4a` |
| `src/adapter/move_legal.h` | `168f142442891da530e7ba66e714d55bf8c5c2ed2502e221a449a8d5a8c1f182` |
| `src/adapter/option.cpp` | `0db80e4b9c4eb84d54864becff6f03bb84e6bd4b41956ff1dce286ecf75251e7` |
| `src/adapter/option.h` | `38f75dfebf9cc077a46ef4ab549b68c4b07587ccc0da55ce109c0b65497ae995` |
| `src/adapter/parse.cpp` | `4141a8968684841c0f71b42e0660d5fbb29c967d62a7a23654a7e4fd215ac526` |
| `src/adapter/parse.h` | `f3020586956c2fddb9ceb92e58d1b109b4bdf5a18b8f58bf435f9480211bbacd` |
| `src/adapter/pgn.cpp` | `fbcf8b19fcfbbe8fe39ee6e1e204489b43211bfe66a720b50abdce6ed826e18a` |
| `src/adapter/pgn.h` | `c1aceb07b6ca953e802e37f62e854129d542d16ea0e3c3639fbc1e1a6deb28aa` |
| `src/adapter/piece.cpp` | `fd1447eca1fbb9acbfe2ce3f50e5360fbd5b123ac6e2f9a972c392ebcdac2c95` |
| `src/adapter/piece.h` | `472bfb1c08600ac48dc1ce2a99df880edd73feb110e8323937f2bfe7fb7d93ee` |
| `src/adapter/posix.cpp` | `914057847d091a14d5c43d1d79ef9c8c9b78cc6b9d452785956806158512ca35` |
| `src/adapter/posix.h` | `f76f53918f6a614c0a37d2f57fc7057bf2a75eff0dfbdb265dc3f3d0eda5effc` |
| `src/adapter/random.cpp` | `8660d59ab35109bae891df55e60b6aa4834735d52403d91216bc0ee22629a355` |
| `src/adapter/random.h` | `7d2fb4e7d754b899813d26d321a5655fe8fefe01d01bafa454e3c813e1d46f51` |
| `src/adapter/san.cpp` | `09ebe2ce1310665cbe65060a0ef3da06a4f59a1584bf80137cfa7f3025e2b9a6` |
| `src/adapter/san.h` | `c964990b3c7d29e53d3c71f576416e0e1ed1065d2355f5eff67cc6ba5f0ff0fa` |
| `src/adapter/search.cpp` | `c5020f11868442bdf4870610753b2c38f5372d654b0a112969b44c96abb621bd` |
| `src/adapter/search.h` | `dd0165cc7584308b8d8a5fa2910f3c1e33ed9f73ab8b9c0ab4caa8873299ac96` |
| `src/adapter/square.cpp` | `2552b64b20625f61ce6a8ab4aeb3fbd122615639dadd36b6e3ab3a541738b74b` |
| `src/adapter/square.h` | `739cf984e016f85579c44c3f0d613eb7670fc8915f41597000615d9c91cd62e9` |
| `src/adapter/uci.cpp` | `97e81f620de30f5c2840e67d03dce71dcaf88f0b05ad51f3acc838ee9cc38fbb` |
| `src/adapter/uci.h` | `d2b687ab5bcd6f86b2c6b317e71e96a8d4aae7313f2ac60792564f2c77a0ec3e` |
| `src/adapter/util.cpp` | `2b61b9375d1abf7a7ff10b912bebbc41393c5e389a95edfc55cc15919891021b` |
| `src/adapter/util.h` | `535b480ab1055599d0adc8911d4fb08375259d46dc3e87c9e9a4f3d4f10bf0e2` |
| `src/engine/attack.cpp` | `2cf5bd409d96ac23510fd093bd838ee2fbffae5682b8bbea135b119b897d21c2` |
| `src/engine/attack.h` | `e556f97663ce225901868ecb74a857bbca7e2cc29b5e0a96835f670cffebbe5b` |
| `src/engine/board.cpp` | `22a32a6e8793b030a7b1fbf038b5efb956ce273ff15cde0774741bcd5e509a5c` |
| `src/engine/board.h` | `06d105991eac1fe37bef5132d9d9e42abbb6133134c79a43ea69506dfc765e97` |
| `src/engine/book.cpp` | `e14de7572942b8be0e9a97cea1455c39e98b7c652a47a044134e42cd2fe84957` |
| `src/engine/book.h` | `f1930f44e80703ba2b8bbb70941e70f5f68600ed416ea5a1bcc0019b51a7ffd1` |
| `src/engine/colour.h` | `937013aea92f72264226573bc3a8d831b4626fc6e1174b509adf606e1700a273` |
| `src/engine/eval.cpp` | `54852b45341434f0dfe9f53b3c5218e76a6b59d9dd1f81ad6fd43ae2929316da` |
| `src/engine/eval.h` | `244f2e43d872beac166f5f26088534b879e530196942bbd6f3413d22006bf318` |
| `src/engine/fen.cpp` | `aec2aef08689b1a5256bfceb43be9faf765adcb22141cff5ddaa5ef5531ac36e` |
| `src/engine/fen.h` | `6f3fd1a7c94151faef3793ac87cb6d5750a91c9471c9ad061f8c53ffb994c44f` |
| `src/engine/hash.cpp` | `b721845f9cde1574038985c8cfd6165c135141314e42173a74ddec783720c5bf` |
| `src/engine/hash.h` | `4cb1b7add8ff7dfb6a9b4ddceede75ef4cf75ee03eb3ac99a2d5cf4af1c1d775` |
| `src/engine/list.cpp` | `6f1727fc488fad1fbd25eea68654d7f48793a3fb0b9a7a6ab726ce0c36c2bbf0` |
| `src/engine/list.h` | `dbf0dc59c69ff58c1c82c430ddb1b1001d62d707e437dbb5b72e55b45853827e` |
| `src/engine/main.cpp` | `7045862c5277c1230cda066b943419f5efd01ab2d1ea6feab1f435c3a80e5f00` |
| `src/engine/material.cpp` | `660e3c4c0840d65d72e48cda99ff6fcf74ae26f70e4c942a770a2069b8e06cf2` |
| `src/engine/material.h` | `8ded95c129ef38127519cd984f10972ad6c4e3714c1fc17ef0943bf99148c412` |
| `src/engine/move.cpp` | `b79852ffaea35e048c0aa9687f7da5780b748288713f67642e3008ea5ab128dc` |
| `src/engine/move.h` | `69ff7a6de499d51a1858c3dde20fabd619d41d2199909076ba26cbc95772c3f4` |
| `src/engine/move_check.cpp` | `eab9d3228e00a26b911770bcd51c7e2681fe23d89dc7dfbe48d16c6b02876512` |
| `src/engine/move_check.h` | `c3645f34f90795b6e9b2f7e789b4f6f3118c10c7adc200f9ebe93116efe6d0f1` |
| `src/engine/move_do.cpp` | `40a1d33b6a3f8a70b1aac2ee48de09b4c395e1ca3a281a0e72baf789cf7afe91` |
| `src/engine/move_do.h` | `d4a701a87c2000ff10aa54fe2705a89d7a8f8174bde06e4ae17afff6b425a44a` |
| `src/engine/move_evasion.cpp` | `d20a6f5b64184f0fd6dfb54ca09f2bfa3407e123baf99e5beb320baf6391321e` |
| `src/engine/move_evasion.h` | `a340a4bc5950ee7f930c6656a07944081e229393be204e4534b10a5cb5db989b` |
| `src/engine/move_gen.cpp` | `cf4e1e57453613ffeef46163a0cba995e1c0c25eb4f601cfa499739b9866cefa` |
| `src/engine/move_gen.h` | `06a4fd6daa8b6bb25928050795474774663ca1c234d6ebe4800b8b0d0cd9e848` |
| `src/engine/move_legal.cpp` | `8e5b64d67104f15926a7ab1640a39ab0db56ee7e011223588558872c4107c9db` |
| `src/engine/move_legal.h` | `64b73fa7779b96355d7fdd31badb0142ce647d0c9530dc70988f2a20a9fef8c8` |
| `src/engine/option.cpp` | `623fe136fc00a848ba782bb1b3a42d3e8e868be4d0da7f3f002e8b1b749d428e` |
| `src/engine/option.h` | `a62a8299471441e83f44e7729d2ba79f4adb9ae05b5d9835849354f7fe533949` |
| `src/engine/pawn.cpp` | `245de61a266c8910b10802c2082baee8128f1fa5fbf6f8bc44e417de7f8d755a` |
| `src/engine/pawn.h` | `508f11a68c8d4c1f006cdffec0d0697131441cafd682bcd4949ee564583a0e24` |
| `src/engine/piece.cpp` | `cd74e72f0b058448ac45e0bf4d3b85d34e47397f8cf410d0e206f4682db62c51` |
| `src/engine/piece.h` | `e0d0757e0158a75f072115146456d52a90756367132c09fe0630e488427f013a` |
| `src/engine/posix.cpp` | `345c95d1d10dc21d5f080c279436680a3d72a41b472c2e706137d01510760550` |
| `src/engine/posix.h` | `7f1df996196a1236d2fe8a9563b8af211f7741b27e4d653fcaac186c760e4bff` |
| `src/engine/protocol.cpp` | `07bb5d34558b82ef12b3944ab39e2869307bc7a25efc41b90fd1eac356aaf46f` |
| `src/engine/protocol.h` | `f1256c68bac1b50e2c747b66d4c5698d89d0da2ab7b70a5768db5d8ecc3e7372` |
| `src/engine/pst.cpp` | `e435b5d5658243da09e91cf1abb07329976d9945eebe71b4be68aeb3bc549e79` |
| `src/engine/pst.h` | `5e3f25bf2a784af4e1fe9e8c6f8867128f1ff4e72eadfa69da7f1e46f94c2cdb` |
| `src/engine/pv.cpp` | `a224d3ade32ac58ccc5815a2da253320b1e6a328fc9b73e8615ff2991e24469b` |
| `src/engine/pv.h` | `e0eb413aed3193fa0fde1402d7426c7bba25fb1cb7dc9b44f507bbae83b7ad52` |
| `src/engine/random.cpp` | `2aa6e3457b31d1417d492e62470c0e2c080323e289db46d7ab202da31d7b60b5` |
| `src/engine/random.h` | `677a55d37d2f1c96707b11cb6f106e2af75f3f6196556173ebc37fdf0f08b9bf` |
| `src/engine/recog.cpp` | `2b10140b9b6bdfccb0b7d8715fe44723f17e9eaef44b5c2c7f3e080c5cc98236` |
| `src/engine/recog.h` | `3f99c0960ac33b8b93a1630228804c9e3dc8650cdd7a8af81fec5b8e5f09f11e` |
| `src/engine/search.cpp` | `df28738fdb4736fdee72557125ebe276ebae90da4aca63e25360d2fd6c7102eb` |
| `src/engine/search.h` | `221dd8244ca640a1ecca6f39c51943755a4eddcb9b5f39181e4c29a5a152ffef` |
| `src/engine/search_full.cpp` | `d20195f0f83351fc2d90f631a1ed5ea3bdf3b8f3fa8277162b10ae805aa1adb5` |
| `src/engine/search_full.h` | `20c1a274af27f878889b5e2d6d434a7663f0e950d4464862239b6b7e28970e49` |
| `src/engine/see.cpp` | `e46c39eeeb2497e967c60da9c2b029df2cc3f9cf50a5a8eef0cf33b19ab66e52` |
| `src/engine/see.h` | `2a50d845f3539e54e4d59b73c676b521e87b226ea90938ddb0636abf2debe37e` |
| `src/engine/sort.cpp` | `c88de22ee52ce0035485d792d9fbfeb8cb6a0e2d0823bbcf55c630b0594b3248` |
| `src/engine/sort.h` | `a0bf242bb1df90e32fb5b4990dc678f58760802cf5846e3429a7cd60a51b38c1` |
| `src/engine/square.cpp` | `a3c441389863039ca7b777a1286acabe3bf3edd62868d8856408468b2cac02c5` |
| `src/engine/square.h` | `d7dc1ae4ec96b955f8ea9b2e6b48044227de4139e6bb9b43f4dc25c07655710d` |
| `src/engine/trans.cpp` | `0979e7a69eeb552ba0b564e9baad1c8025362f9927ae7455ae9be4e99e40283b` |
| `src/engine/trans.h` | `9ef62b52b06875fca08b74795fba71966021a117a5cd59de25bd466feeb3d703` |
| `src/engine/util.cpp` | `58d76e07e6746d052321c130038611760fbbfe2a78c604bdb84f2b8fd3916b2e` |
| `src/engine/util.h` | `d2160affbc994437ee3b1cf250f4cc23ec182ce20bbc42227a632707f2f3efeb` |
| `src/engine/value.cpp` | `fa2add53b86755fd4eb00886ec489a8c8cc9b37b9bee0d427b11f3d72e4b38d5` |
| `src/engine/value.h` | `b4610cb2c7feb4a6d6c76358955a66da6665991948507dd155ebae000412abbe` |
| `src/engine/vector.cpp` | `1acb4f91b610c4ed670586cc51c4b5e4b051caab775497d26531708fd7f0d76a` |
| `src/engine/vector.h` | `537f8ebc37bcb7f8b011dd2c9aab259201afda14a67e12c63df04bea28720907` |
| `src/frontend/atak.cc` | `1feaaa8b0fc52d4ec63d2e9a56337131eca19dd66cc065aa203e20c513a3ec3b` |
| `src/frontend/cmd.cc` | `de4cd63e9bd49e6f67a33c990d7f01f02d3e9fbb81c6a8f8ad961cb74b625f3d` |
| `src/frontend/common.h` | `da6ced3f7e51cedeb3f7fc13c19238b14a35a0824ce401e6b8948154de0645d9` |
| `src/frontend/debug.cc` | `31b65e5ad574e636070541835b82a8ba9db3c10e038d906b5bc33b6ca1b34779` |
| `src/frontend/engine.cc` | `5b2bef370fe410485cacc7d8038385c3d8c297eb9eba36b46b9f89234a0d59ba` |
| `src/frontend/epd.cc` | `85536fa252d11a147190d7831cceb0a950f65a31e17dd14c835cce641c1c44f3` |
| `src/frontend/genmove.cc` | `e9cbbcc2ec62acde4b17d058371184926356afb240c1881accfe63d2c4aadad7` |
| `src/frontend/init.cc` | `b45183c57c476c650eb78cf5f09ee8156776900aa3f5e55b9e94b99f6be3d787` |
| `src/frontend/inlines.h` | `e05ead7e600f6835f3fa900e60c2c30ad95abd4cbef0a79b779e0c56d1cb49b1` |
| `src/frontend/input.cc` | `9945a66b011e5514f13f07f11745d051e49dca649d0e0d5087f4ca22d430143f` |
| `src/frontend/lexpgn.cc` | `9460de730b0689ccd345e6d017239bfe14d50847ec59a6b4684aebfcdbc2e243` |
| `src/frontend/lexpgn.h` | `0472e057c611a977d747d51b932a713f67b580234211f379fa798c3d8aab84cd` |
| `src/frontend/move.cc` | `8d8ce0f3b785e70c189b60796948dc96dbb30fe03460752ff62cbf36ade8bbba` |
| `src/frontend/output.cc` | `fa6120c918b149ae8496ee0631cf2fcc66f2f1611dd5fc0d9bbd5d0d83d05ac4` |
| `src/frontend/pgn.cc` | `1a5f793ad7a567622884e85c46b66e0f4d799fd251101525a3d3633f44de55f0` |
| `src/frontend/players.cc` | `dacedea679c9b6ba2a178cf2bcc0caa26b6f2649ad74de10f5089fe289e95560` |
| `src/frontend/solve.cc` | `8bda867343fa2276c7ec7da7537badf000e99f0f5ca376c29160499a022df06a` |
| `src/frontend/swap.cc` | `44811d1de66ba52285145ddbea60a81b22de057cea8b76e61f0a11a8b68a77be` |
| `src/frontend/util.cc` | `10933e9b59c2c3c529ea8d10f4919494c734a6542c5ff8f8d9d12c8c9afa4602` |
| `src/frontend/version.h` | `f185111cc30faacfb20c237fa4a946408a94a7fdeaa2297a1dc559cb84948834` |

## Search patterns

`fopen`, `fstream`, `system(`, `popen`, `exec`, `fork(`, `socket`, `getenv`, `unlink(`, `remove(`, `mkdir`, `rmdir`,
`rename(`, `asm`, `__attribute`, `#pragma`, `readline`, `setenv`, `pipe(`, `dup2`, `freopen`, `open(`.

## What was found

- Build commands: `printf` writes three definitions into `src/config.h` and one include line into
  `src/GCint.h`, then one `g++` call. Run command:
  `./gnuchess --uci`.
- With `--uci` the program passes its standard input to the engine thread through a pipe and the answers back. The command
  shell of the program, with its commands that read and write games, positions, players, books and log files, is not used.
  The other half, which reads `HOME`, `XDG_CONFIG_HOME` and `gnuchess.ini`, is not started.
- The engine opens an opening book, for reading, only if `OwnBook` is set, and it is off by default.
- One command of the system is started: on an interrupt signal (SIGINT) the program calls `system("stty sane")`.
- No network is used. No inline assembly and no code that runs during the build.
- Memory faults are possible: fixed buffers, and lines longer than 4096 bytes are split. These are faults, not hidden
  behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
