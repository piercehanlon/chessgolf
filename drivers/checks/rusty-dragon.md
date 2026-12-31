# Safety record: Rusty Dragon

Source key: `git:https://github.com/g-c-3/rusty-dragon`
Saved copy: `github/g-c-3__rusty-dragon-f6c7c2d58d37.tar.gz`
Commit: `f6c7c2d58d37ef9bda8e705cb0d912e279c96306`
SHA-256 of the saved copy: `75be2a6c5f33487c359096f2b5332add9f089cdccd98aceef15ea6c6aef185d3`
This matches the checksum listed in `sources.json`.
Date: 2026-12-28

This record covers only the files that the commands in `rusty-dragon.engine` use. It was made by reading them. Nothing from the archive was built or run.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `Rusty Dragon.rs` | `9488e52e340503823c1cf170a95840fbe1f78eae6cb3c606e3eb662af3ddba5e` |

## Only searched

All other files: `README.md`, `LICENSE`, `versions/`, `index.html`, `pkg/`, `wasm-engine/` and `.github/`. Neither command uses them. `versions/Rusty Dragon (record).rs` is byte for byte the same as the file that was read.

The web version is not covered. `index.html` lines 9 to 11 load fonts from Google, `pkg/` holds a prebuilt WebAssembly program and its loader, and `wasm-engine/` needs a package that is not saved. None of this may be run without a separate check.

## What was found

- Build command: `rustc -O --crate-name engine -o engine "Rusty Dragon.rs"`. Run command: `./engine`.
- The source is one line. Its only import is `std::io`. It has no `unsafe`, `extern`, `mod`, `include!` or `env!`, no attributes that run code at build time and no Cargo build script. The only macros are standard ones such as `print!`, `println!`, `format!` and `vec!`.
- It reads lines from standard input and writes to standard output. No network use, no files, no other programs, no environment variables.
- Line 1: a badly formed `position` command, or a position without a king, makes it stop with an error. `go depth N` and `perft N` have no limit on time.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running out of memory or processor time: keep the memory, process and time limits.
- The build needs a Rust compiler. Give the sealed setup the compiler's own folder, read only, and not a launcher that reads settings from the home folder.

Result: may run
