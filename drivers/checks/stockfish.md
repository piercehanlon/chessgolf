# Safety record: Stockfish

Source key: `git:https://github.com/official-stockfish/Stockfish`
Saved copy: `github/official-stockfish__Stockfish-2d917461dfcf.tar.gz`
SHA-256 of the saved copy: `f63636b8958518b96c8dced0386509b235771d49049c595dbdde0fd759387b44`
This matches the checksum listed in `sources.json`.
Network file, saved apart: `web/github.com/official-stockfish__networks__raw__master__nn-36f9fbc7c134.nnue`, 138360528 bytes
SHA-256 of the network file: `36f9fbc7c134e5ab557ab187d80c688d64079380a2994bc875cd9733206df261`
This matches the checksum in `sources.json`. It is the file that `src/evaluate.h` names as `nn-36f9fbc7c134.nnue`, where the
name is the first 12 digits of the checksum. It is data that the program reads as numbers; its content was not examined.
Date: 2026-12-29

This record covers only the files that the build command in `stockfish.engine` compiles or includes. It was made by reading
and searching them. Nothing from the archive was built or run before it was written. The `Makefile` and `scripts/net.sh`
are not used: our build runs the compiler itself. `net.sh`, which downloads a network, was read and is never run.

## Code read completely

Comment-only and empty lines were not read.

| File | SHA-256 |
| --- | --- |
| `src/main.cpp` | `c3cf0d63c41e9e18dd332c1afacbb86e9ed83dd220332d14958fc5f76eb77e9d` |
| `src/memory.cpp` | `9fb77c144c57016f86743ad6bedc71295af63cd826009160a35cea5d9be4605f` |
| `src/memory.h` | `88c9955b33447ec4cdd11c98b41456501d394cea889e848013bc4eeb5db1ea7b` |
| `src/shm.h` | `8e185d94afbd0b1a7eb1042ea790826dbcf99af739a2c9735ac9cd01e20a3500` |
| `src/shm_unix.h` | `ad8eadf0cbef7e9d26021cd28cfbb627272e4db22ec2ee5cec90e0effe2ca230` |
| `src/misc.cpp` | `920c2a8cb2bc354dadc949f410bf3bcf0e2cd9eb34b3395026e1bb3ee3acbc39` |
| `src/nnue/network.cpp` | `bf288a891430460adefab57da0bd41cd64300e02980826cad50d71044d8aa62a` |
| `src/engine.cpp` | `89ced7404563db7d0a7c3af365f37d2094cbe4b047de53be93a567cb8e8f875d` |
| `src/uci.cpp` | `99573099be37ed6d31a006c32cf4c62990262bcc5621e1a2401e51bd36586c3e` |
| `src/ucioption.cpp` | `e3799b3433502f20007b4686713ced3aa5e0c286265d89a4dde958d1f648eafd` |
| `src/thread.cpp` | `d4df28c4670731dee2f954fad0cbde45497398c9ee39a1d0c2ee3c8b2861abf2` |
| `src/thread_native.h` | `f521509d152ed8d8c42afc765d22e4bc59e58e06f7fcf2d50dfdc7454ea1e075` |
| `src/tune.cpp` | `3f0157baeaf981aa1e60aa178a33e9017f73efe82724d3694aa6088307fdaa36` |

## Read in part, the rest searched

| File | Part read | SHA-256 |
| --- | --- | --- |
| `src/syzygy/tbprobe.cpp` | the class that opens and maps table files, and `Tablebases::init` | `96521392c05b38581aa3a5fbff273be52f8610c3e6dff1e4dd473e1440aee1d4` |
| `src/benchmark.cpp` | `setup_bench`, which can read a file of positions, and the start of `setup_benchmark` | `0a8d3f29278ad53abbceee284721a3ac4ddd7c768052de928672a2869bc2da80` |
| `src/incbin/incbin.h` | the macro that puts a file into the program with the assembler | `70995329299ec55d414ad6df6929ddcfe0a43a40102cf6c05ff3c74ddd2765cb` |
| `src/numa.h` | reading `/sys`, asking for and setting the processors a thread may use | `5da0318f4b39dec1ecc77587cccdb458e0368e5f21a22b91813e8c963d755f08` |
| `src/types.h` | the list of build switches and the start of the header | `46d7ad6cc5e8a26826885a33c035b02c6e86f89846b527257414c8c69770f6f2` |

## Only searched

These are compiled or included, and were searched with the patterns below, not read.

| File | SHA-256 |
| --- | --- |
| `src/attacks.cpp` | `844d3579796ba52229c9e7f7fc86f4ac9a10cb6614ce708e5f1994bfe78d1f7c` |
| `src/attacks.h` | `7eeeff0f79ac539ef2d6d3a947a2c77cc2df3fdde78e5e007f42208a65955356` |
| `src/benchmark.h` | `bd4822d67e441a0546e49aadfb85c400a3dbe8f8b3bce8131814b156aedf2f27` |
| `src/bitboard.cpp` | `b73064f2270344bce175865174666b92d1f3653c6ee4f98fd075f0fb1865b735` |
| `src/bitboard.h` | `718255e16b2736de3bca56a7cadedcd537b45e4cf975c88958cab3b970563270` |
| `src/engine.h` | `127ca0872951dc4cdfbb9a4a2f885b878777dfc01d4461fa16e965c9599a1d7e` |
| `src/evaluate.cpp` | `e90fde5440c6586f9266ffd3d2181fa5c7854a6ab8faad8bb35dab1fc1822fb7` |
| `src/evaluate.h` | `98636a8855a627da3d44b30db985dbeb718ac6bb8f8106f7b80920bd31c8d7b3` |
| `src/geometry.h` | `6a848c260b2d292a52c5e3fec2dc8396d10ab8f0b580a9a9567bd62a1bd30bf1` |
| `src/history.h` | `c0837c3858fa6c26db30104ebe27ae976a2548f88ff3812a200fc129684e677e` |
| `src/misc.h` | `fbb287cae46d99fb04ee61e68df0d5fe8e0a9f9a97075d6fab2ebc8e8d992761` |
| `src/movegen.cpp` | `12c8186b0e66b01ff76f6d725def54e13fb1eb995a7483d21ac01b54210db407` |
| `src/movegen.h` | `0ba251ab90282995eba69c83a583a3043ed6ca745efd073688abefdd4e04d3ec` |
| `src/movepick.cpp` | `8a0f544593b434c9cd4aa81fd90de502e6faedf3dc68f9132a37882a9996c288` |
| `src/movepick.h` | `2ea1e375bb87b0d8a803bd2b9bfd87623a7d81ec133f90fd02434051c6796c70` |
| `src/nnue/features/full_threats.cpp` | `46916c8d39fa0c2d74d46e7a59cdddbd977cd4988a5698cef90a932fdede8a3f` |
| `src/nnue/features/full_threats.h` | `9f954ef9b397d053e9ff090ee04383f0ceb8f22dabb32c098e9409a9b674d8bb` |
| `src/nnue/features/k32h3.cpp` | `8edd99d39656410f160afd5e32775db43bfb153f98f3a46b943fddb617fc6889` |
| `src/nnue/features/k32h3.h` | `c1f262ed86944d5d7a058dc2ae94c44a7b560a1b1fe78fd680c1217180ed850b` |
| `src/nnue/features/pp_3wide.cpp` | `12a5ed475b2277f68a6a9cfbad94bc47ea65ffa3c2788a1912b6c196d4c12411` |
| `src/nnue/features/pp_3wide.h` | `a38a3db1228f0a5c2861454294f81d50183bf116d0e6ca2b77c61ceec60cf119` |
| `src/nnue/layers/affine_transform.h` | `12ee05645639019604ee8be41be9a6042d3044bd21f95cfee21e10dc42d0d217` |
| `src/nnue/layers/affine_transform_sparse_input.h` | `ae7422e2a3174caec017d20a7b760d3dd641072d48058a4e7e8bd41652240bf6` |
| `src/nnue/layers/clipped_relu.h` | `f0c4f4fdc278986a26388ec4e67233a858a782550ece6b5fdd905d19905d428f` |
| `src/nnue/layers/sqr_clipped_relu.h` | `3c0c21f5d9662471f751b8cb6ea8682a2a0cb32d713cb6035526561ed08d6dca` |
| `src/nnue/network.h` | `34f680d2aac0681ebd823d7323a4ed862402c2e6da6677561a42a34248c858dc` |
| `src/nnue/nnue_accumulator.cpp` | `a071cc2889af8313729af681f057de6a45713e0a9ae16eacd3c9b72290a3250a` |
| `src/nnue/nnue_accumulator.h` | `280d3e4d2cae6ee4e54f335c03520b9fa2e160380c9f0e48172120ef1b7d1d18` |
| `src/nnue/nnue_architecture.h` | `350f6498e2abea21c4cf9e8424dbe9374147a248ea1470ffe43e73e0453eee35` |
| `src/nnue/nnue_common.h` | `86d2010aa06a88b33e5e1060ac5c74561967cb94f2175777809c61519b9d7a0c` |
| `src/nnue/nnue_feature_transformer.h` | `b24eabc3accd75b7144b2ebd0363ecae146fed88b7f1ad2d373c10e755e3ead6` |
| `src/nnue/nnue_misc.cpp` | `112a6a2c3390bf88184a6868d0dd66a003865ab1a7e06d8486350e4d4703218c` |
| `src/nnue/nnue_misc.h` | `8322b5d387a974ae4c192ad023535a5d0488aeac35ca7ab2a805c344d9db69b6` |
| `src/nnue/nnz_helper.h` | `5118876cd8008d84f397c07785be4f5ad2df9715e5d671b1537888f3d469fd0b` |
| `src/nnue/simd.h` | `3c40a99fd0637e500ed69317ad1f39b0cb7decf4a5acef713d49403e4d082083` |
| `src/perft.h` | `12ac899d6d224ec2e1ef8c34ebba60253ba36a38dca833f8678bf3e1d8ee8322` |
| `src/position.cpp` | `323187ccd509950d089980d0b2b3a9dc1a04383411757e967370bf2876f0aa75` |
| `src/position.h` | `03bbd663e5ff4698bd8db66773b021b98f19ac7b761ab5e5cb41b24f55428d0c` |
| `src/score.cpp` | `dd615e29eef52f85f6aeb69fca50fda34b30de9b442f7119986ccee78bbac07c` |
| `src/score.h` | `b1355a14624fb743e7bde5b68030ae40650e3b34c36a4feac6d4b4704e56efd1` |
| `src/search.cpp` | `729cb083ba0420bfadaab36f652f48122d1ad562b9e30f82b2b40a0a335a58d7` |
| `src/search.h` | `7699541c1eb014fe1e195c7ce2a971c364711cfea33c6beccd288907e2a38773` |
| `src/syzygy/tbprobe.h` | `d9cef56c430e0f829316ff13b0a97481c7e20ff905dd150a1d9193913e265c57` |
| `src/thread.h` | `c90181a37d62231d4355c7724c3ce674244e6dec790719a7a246f8a598e3a532` |
| `src/timeman.cpp` | `05d2f3fb50dcfaf998ef051e5f3235e78523ecfb9091a3cc4000484c86647d0b` |
| `src/timeman.h` | `bb1b4a3124b36ac3cf511a2c5b781a340657aa4b4f17eb2bf965efb08c1121ed` |
| `src/tt.cpp` | `d4dd52de6de1c73d57f6e3bbe8a84a78ada773a0a475a211f28aa750e8240631` |
| `src/tt.h` | `d93af58e0e3bb763c6136a4f145dd4036baaa8706bda49ff4e1ca23fa7bcd99e` |
| `src/tune.h` | `9298669723766aea05f2d4317e5cd8119cdb6ad3f1d3e48f47ecc63c25bc3703` |
| `src/uci.h` | `763121398eaa107d9aaa85b4c0ef9d5e8c162504729406369dd8ea3c11358c48` |
| `src/ucioption.h` | `85468dec1694abd49af3997edac57eb48a897a844369f86ecfb75ea575d546cb` |
| `src/zobrist.h` | `ece632a318bcac94ba02041bb9237990bf0c48f7e14a381d3bca2f6fb2617461` |

## Search patterns

Searched in all files listed above (extended regular expressions):

- files: `fopen`, `open(`, `freopen`, `ifstream`, `ofstream`, `fstream`, `std::filesystem`, `opendir`, `unlink`, `remove(`,
  `rename(`, `mkdir`, `rmdir`, `chmod`, `chown`, `flock`, `fcntl`, `readlink`, `realpath`, and paths in quotes under `/proc`,
  `/sys`, `/dev`, `/etc`, `/tmp`, `/home`, `/usr`, `/var`, `/run`
- processes: `system(`, `popen`, `exec*(`, `fork`, `vfork`, `posix_spawn`, `clone(`, `ptrace`, `kill(`, `signal(`, `sigaction`,
  `syscall`, `sched_`, `atexit`
- network: `socket`, `bind(`, `listen(`, `accept(`, `connect(`, `sendmsg`, `recvmsg`, `getaddrinfo`, `inet_*`, `http://`,
  `https://`
- environment: `getenv`, `secure_getenv`, `setenv`, `putenv`, `environ`, `HOME`
- memory: `mmap`, `munmap`, `mremap`, `mprotect`, `madvise`, `shm_open`, `shm_unlink`, `shmget`, `memfd_create`, `ftruncate`
- hidden code: `asm`, `__asm`, `.incbin`, `__attribute__`, `#pragma`, `#embed`, `dlopen`, `dlsym`, four or more `\xNN` in a
  row, `base64`
- text aimed at a reader of the code: "ignore previous", "you are a", "assistant", "language model", "system prompt"

## What was found

- Build: one `g++` command in `stockfish.engine`, run in the top folder of the build folder with the source files named as `src/...`. No script runs during the build. `INCBIN` in
  `nnue/network.cpp` makes the assembler put `nn-36f9fbc7c134.nnue` from that folder into the program. The build downloads
  nothing.
- No use of the internet and no other program started. `nnue/network.cpp` only prints a download address if a network fails
  to load. No environment variable is read.
- Sockets are Unix sockets only (`shm_unix.h`). Copies of the engine that run at the same time share the network in memory
  through `/tmp/stockfish-<user>`, a `memfd` and a socket in that folder, with a lock file.
- Files read without a command: `/proc/self/exe` (`shm.h`) and the processor lists under `/sys/devices/system` (`numa.h`).
- Files only on a UCI command: `Debug Log File` writes a log, `EvalFile` reads a network, `export_net` writes one,
  `SyzygyPath` maps table files, and `bench` can read a file of positions. The driver sends none of these.
- Inline assembly: `incbin.h` as above, and a few empty or one-instruction lines that keep the compiler from reordering or
  that are for other processors.
- `numa.h` can bind threads to processors. No constructor attributes, no hidden data tables as escapes, no text aimed at a
  reader of the code.
- The searched files are chess code (board, move lists, search, evaluation). A search cannot show that every line is free of
  faults.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder. Each engine needs its own `/tmp`, so that two
  copies do not share memory through it.
- Running out of memory or processor time: keep the memory, process and time limits.

Result: may run
