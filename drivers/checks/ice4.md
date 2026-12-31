# Safety record: ice4

Source key: `git:https://github.com/MinusKelvin/ice4`
Saved copy: `github/MinusKelvin__ice4-fabe3b1a805a.tar.gz`
SHA-256 of the saved copy: `2eb39dbbedd560175a25e1c3e84f2985ea548f30bc60c457ea9fa4c84f736df6`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers only the files that the build command in `ice4.engine` compiles. It was made by reading them. Nothing from
the archive was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `src/main.cpp` | `03d46d6e447c9e888c404e29e5dda04be3e5610dfdba6b005af6f44ef0d287ce` |
| `src/everything.cpp` | `fe044ac8122557e7b021ba152ab902e6dd3de3b557787bc5f373ec30a6fe1cb7` |
| `src/consts.cpp` | `e4febc7e5b59fec936ce7b864e6e37698ea6f0b4383bb47cbb3c6b2bb3f8bba9` |
| `src/eval.cpp` | `18329dbe976b4254c25b5cdaf23a405a0b1f8ce74c17c9c8fb36409444ab9d1b` |
| `src/tables.cpp` | `5914b18d330f7ee3cd5b21dc4389a188d9f2514db5e31b66efd814f213a3c714` |
| `src/board.cpp` | `ae1fd37e64b6214a324d8397ef76a5808c87769091e2d460b992f4f3c8e20d6d` |
| `src/search.cpp` | `94a390c699d1439602af9c3f45969674e71c2b2562e9c90ba389beb27967e9fe` |
| `src/uci.cpp` | `29a1c42dc3338609f8285d998f44a43f84cf812253c9a299f6c889a6594db891` |
| `Makefile` | `1a71bd6e6e7d1f79689f7b820cc24683a89de2f4d992813a7174984446bd2597` |
| `Cargo.toml` | `0a45291637380f4668c1d2ce289849a789ba5753500f73a2240cff6b57e8a46e` |
| `build.rs` | `20c1acff8ca32ec9e552d0021f9be40b350952527f8ee518b1c19585f4427063` |
| `compress.sh` | `e73b058dd4f39bd997a142f8962996378e5c8a77cb6c38a9bc653e19277b392e` |
| `README.md` | `f546f2b85db8584cb3350464fd88eccdc1c5cfe2987ccf76c8dbff4d4b2af1aa` |

## Not read

`minifier/`, `trainer/`, `Cargo.lock`, `make_ice4_logo.py`, `commit-msg`, the pictures and `LICENSE`. Our build runs no
Cargo and none of these.

## What was found

- Build command: one `g++` call on `src/main.cpp`. Run command: `./engine`.
- Standard headers only. No program is started, no network used and no environment variable read. No inline assembly and no
  code that runs during the build.
- One file is opened: `init_tables` in `src/tables.cpp` reads `/dev/urandom` once, for its hash keys.
- It reads commands from standard input and writes to standard output, reads a steady clock and starts one search thread.
- Memory faults are possible: the list of past positions holds 256 entries and is not checked. These are faults, not hidden
  behavior.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- A crash or endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run
