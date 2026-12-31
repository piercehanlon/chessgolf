# Safety record: sunfish.lua

Source key: `git:https://github.com/soumith/sunfish.lua`
Saved copy: `github/soumith__sunfish.lua-9207812e714a.tar.gz`
Commit: `9207812e714a7a1f299743bcac0832c05d69bcbc`
SHA-256 of the saved copy: `46ffa8c1f1427bcceecf6424999f02fe5924d4e9ec9092b8470392822b78fffc`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

This record covers only the files that `sunfish-lua.engine` uses. It was made by reading them. Nothing from the archive
was built or run before it.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `sunfish.lua` | `d2170c1a3ff683ecfa83019389fb57f3d29ab1d5785e3f79b6863680a989bc97` |
| `README.md` | `939b233b777a29411f4050ad171ecbb6324d6ee73f27331c47505d723ca2aabb` |

The archive holds no other file.

## What was found

- The only input and output is `io.read`, `io.write` and `print`, on standard input and output. No file is opened.
- There is no `os`, `require`, `load`, `loadstring`, `loadfile`, `dofile`, `package` or `debug`. No library is loaded
  and no typed text is run: a typed line is read as two squares.
- No network use and no other programs.
- The transposition table is limited to 1,000,000 entries and can take much memory in a long game.
- When the input ends, `io.read` gives nothing and the program stops with an error.
- Nothing in the files reads as instructions to the reader.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder and the read-only system folders.
- Running on without end or without limit of memory: keep the time and memory limits.

Result: may run
