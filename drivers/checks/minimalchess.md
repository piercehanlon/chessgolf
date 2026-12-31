# Safety record: MinimalChess

Source key: `git:https://github.com/lithander/MinimalChessEngine`
Saved copy: `github/lithander__MinimalChessEngine-0f3183742ec2.tar.gz`
SHA-256 of the saved copy: `3de9fbb3667e1ba51e0d4291353977d6a15649e8bf96585f8ca290dbf06d5533`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

This record covers the two projects that are built, `MinimalChessEngine` and the library `MinimalChess`. It was made by
reading them. Nothing from the archive was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `MinimalChess/Attacks.cs` | `f42f8cf90f3d6d2b5f2b2a89715e9d9ba0e9da0f93140fbfc1b67199ff012efc` |
| `MinimalChess/Board.cs` | `33243a2b998f7f2d23399b3f215c86fc582f30c99d4ff1e94de97751c0e98c7b` |
| `MinimalChess/Evaluation.cs` | `3b2102809ff05cee910ff8f0dfbb05f16fe543e894b9d442851466d54ce44e41` |
| `MinimalChess/History.cs` | `c9c978fa4648f27608966ea5c0c6c3086ede2aa985f1486e8a688f4305ead036` |
| `MinimalChess/IterativeSearch.cs` | `a177ff4ca5631ddfaaa66d37f7ed5c95a781e748d988ca67032cdb372b005702` |
| `MinimalChess/KillSwitch.cs` | `7ded80ee35ccf8c4a27d3de96a78340a057f8a0f3429d3edb31e6b46cc041444` |
| `MinimalChess/KillerMoves.cs` | `c47fd2c9b25cc62d6553f55bc0cf89c831d63af6025559082c0d623ccf0c27d6` |
| `MinimalChess/MinimalChess.csproj` | `e4ba9fd888034290e9f14b900c13efa6ebed14ecf041b89771a5862e6c8dd136` |
| `MinimalChess/Move.cs` | `1a8e2c80176d6056eb38678084e143bf7938344fe0753a9e0f8fbf17c9d75a7e` |
| `MinimalChess/MoveCollection.cs` | `7165e9fcd2c3283a7332ffc9fecb5e7903ed6e8b094cb380aad27704f206478a` |
| `MinimalChess/Notation.cs` | `3b3944d73c414ec2cefced2f0b08c5a444355dc31aed1bcab8bd7199b8d47adf` |
| `MinimalChess/Piece.cs` | `703cd7f15bba6763ee25d955151d1203bfa29c757343224c7760d00a00a4e5da` |
| `MinimalChess/Playmaker.cs` | `6e4fd47779ea75c9a551fd0ba1e3ffb9d60b1123208d1ee99140f0960d9216c4` |
| `MinimalChess/SearchWindow.cs` | `7d02bc7b136902e4c1c9ad1d7f44258152411c85bdd8f6abf3d39d6cd35dc7d3` |
| `MinimalChess/Transpositions.cs` | `41a4a462c91bdae072cc8374d1cc9b953bf7886121a899f64f2ca7d22193edca` |
| `MinimalChess/Zobrist.cs` | `2eb847180b9a88c101202edb44f7d1b6ef1336dc69e17df48e318b9d61b50e60` |
| `MinimalChessEngine/Engine.cs` | `21f1e3767c708a783e9b93aaa25e556aeadc87890bb4870cd8c05478dd43186f` |
| `MinimalChessEngine/MinimalChessEngine.csproj` | `92205239f14beb1c6ed6b98462a7566efa0191e8dffebed88605155bf87877ae` |
| `MinimalChessEngine/Program.cs` | `59d57b70a30f780d50fe85570c03ba54d446ea38db0287e5dc78192316b31651` |
| `MinimalChessEngine/TimeControl.cs` | `e99f9c4930144a119d8e9215e4a1f892e46319068b96fd33ab85dc903001a736` |
| `MinimalChessEngine/Uci.cs` | `1805581c06d2297ae856876c876c534c90123bdf4d8499d7e88885ed944c8cf6` |

In `MinimalChess/Evaluation.cs` the code was read; the numbers of its tables are data and were not read one by one.

## Not read

The project `MinimalChessBoard`, the `.pubxml` publish profiles, `MinimalChessEngine.sln`, `engine-interface.txt`,
`README.md`, `LICENSE` and `.gitignore`. The build does not get any of them.

## What was found

- Build: `dotnet build` of `MinimalChessEngine/MinimalChessEngine.csproj`, which refers to `MinimalChess`. Both project
  files name only the standard SDK and `net9.0`: no packages, no build targets and nothing that runs during the build.
- No file is opened, no program started, no network used and no environment variable read. No calls into native code and
  no `unsafe` code. It starts one search thread.
- It reads commands from standard input and writes to standard output.
- A command with words missing, or the end of its input, makes it end with an unhandled exception.

## What the sealed setup still has to prevent

- Any network use, including by the build tool itself, and reading or writing outside the engine's own folders.
- Keep the build and the engine inside the sandbox with memory, process and time limits.

Result: may run
