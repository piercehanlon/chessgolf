# Safety record: FullChess-512

Source key: `git:https://github.com/cuneytinan/FullChess-512`
Saved copy: `github/cuneytinan__FullChess-512-4c0d87bb587a.tar.gz`
SHA-256 of the saved copy: `99121f7ffc9d1e97fc2d751a8f2b552632aa90ac4b3b67d8f412e8bfa1749e5b`
Date: 2026-12-30

Read before anything was built: all of the code of `src/fullchess-cpu.asm` (its Turkish comments too, as far
as they were followed), `README.md`, `build.sh`.
It has no include or incbin. It uses int 16h and int 10h (boot), or int 21h AH=01h and int 29h (DOS), and
writes only its own memory. Not used: `bin/`, the `.bin` files, `tools/`, `docs/`, `test.sh`.

Result: may run
