# Safety record: FCP

Source keys: `https://gist.githubusercontent.com/fogus/1478126/raw` and `https://www.quirkster.com/iano/forth/FCP-BOOK.F`
Saved copies: `web/gist.githubusercontent.com/fogus__1478126__raw` (`FCP.F`) and
`web/www.quirkster.com/iano__forth__FCP-BOOK.F` (`fcp-book.f`)
SHA-256 of `FCP.F`: `328536a0ed330f1c3e56c4bce3ca6e43d2317af9c3c1769bea0189c4ddd85f8d`
SHA-256 of the book: `edf6326c88caca8303590f93b771b6e1cb34c048283661189bea52d21d1ebdd4`
Both match the checksums listed in `sources.json`.
Date: 2026-12-29

This record covers only the files that `fcp.engine` uses. Both are single files and were read completely before anything
was run. The third saved file, the author's page `FCP.html`, is not used.

## What was found

- The only input and output is the Forth console. No file is opened or written, and no program or library is loaded.
- The only file read by name is the book: `INCLUDE fcp-book.f`, which runs it as Forth. The book holds only calls of
  the program's own words `initBook` and `line:`, a marker and a count of bytes used.
- `EVALUATE` is used in three places: by `:inline` for the program's own definitions, by `bench` on a fixed position,
  and by `FEN` on the word after a position, which would run typed text as Forth. We do not type `FEN` or `bench`.
- Anything typed at a Forth system is run. The driver types only the lines that the engine file gives, with two squares
  and a letter in them.
- No network use and no other programs.
- A search has no time limit of its own until `st` is typed. It also ends when input is waiting.
- Nothing in the files reads as instructions to the reader.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder and the read-only tool and system folders.
- Running on without end: keep the time limit.

Result: may run
