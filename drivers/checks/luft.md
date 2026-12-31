# Safety record: Luft

Source key: `git:https://github.com/m-de-graaff/Luft`
Saved copy: `github/m-de-graaff__Luft-e9285dbcac3b.tar.gz`
Commit: `e9285dbcac3b27829cfa39148a404d7f352507d3e0147689c7fb33dc769ea4ec`
SHA-256 of the saved copy: `2039f74d15e9cdb40a42d6f9bcec237b58d30a1496c45f97159226552778d11c`
This matches the checksum listed in `sources.json`.
Date: 2026-12-30

This record covers the files under `src/`, which are all that `luft.engine` builds. Nothing from the archive was built or
run before it was written.

## Files read completely

`src/main.rs`, `src/lib.rs`, `src/uci.rs` and `Cargo.toml`.

## Only searched

The other files under `src/` were searched for every `std::` path, `unsafe`, inline assembly, outside functions, file,
process, network and environment use and the macros that read files at build time. There is no build script.
`tests/`, `scripts/`, `docs/` and the other files in the top folder are not used and were not read. A file there holds
working rules for an assistant; it was treated as data.

## What was found

- Build: two `rustc` calls. Run: `./engine`.
- No file or network use and no other programs. The only argument read is `bench`. One thread runs the search.
- No `unsafe` code and no code that runs during the build.
- The hash table can be set up to 4096 MB with a UCI option; we do not set it.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or writing outside the engine's folder and the private temporary folder.
- Running out of memory or processor time: keep the memory, process and time limits.

Result: may run
