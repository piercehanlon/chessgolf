# Safety record: Carnatus

Source key: `git:https://github.com/zserge/carnatus`
Saved copy: `github/zserge__carnatus-79f89cb7a22b.tar.gz`
SHA-256 of the saved copy: `2d17ea8f5dfdc3ae73b35d4c20588e1eb32920af4041746f43891db7a9684af0`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

Made by reading the files. Nothing from the archive was built or run before it was written.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `main.go` | `9d2b2d1a9f7747c608a3775083bba055bc86c2e51447d642974359bd211cce3b` |
| `chess.go` | `272946a132b9f03a72f780edfad855f35f7e3230b4ac87bf76025f7653b1efe6` |
| `go.mod` | `1757b3e3cfebd57134968296cf5c05c27e699522ef18ba41edd33f247a3655b1` |
| `README.md` | `b52672c05bcb07b08f16c8468345250faaab01a9fa3107dc87a8fd02f1d88f43` |
| `.gitignore` | `7709d5824361e1f49712c8f1d9247efd5d1dde5271428478b7ea582175531891` |

The numbers in the piece tables of `chess.go` are data and were not checked one by one.

## Not read

`chess_test.go` was read only in part and `LICENSE` only in its first lines. The build does not use either file.

## What was found

- Build: `go build` of the two source files. Run: `./engine`.
- Imports are `bufio`, `fmt`, `os`, `strings` and `errors`. No file is opened, no program started, no network used and no
  environment variable read. No cgo, no assembly, no `go:generate` and no outside module.
- It reads commands from standard input and writes to standard output.
- At the end of its input the UCI loop reads empty lines forever. A time limit has to stop it.
- Its table of positions is cleared only after 10,000,000 entries, so memory can grow large. A memory limit has to stop it.
- Bad input can index past an array and crash it. These are faults, not hidden behaviour.

## What the sealed setup still has to prevent

- Any network use, and reading or writing outside the engine's own folders.
- Endless work: keep the engine inside the sandbox with memory, process and time limits.

Result: may run

## Black's moves

Changed on 29 December 2026. The start command had put an invented list of moves before each position, so that the engine
turned its own moves for Black. That is more than a position, so it is gone: the engine now gets the position alone and
runs with the family's command.

Read in `chess.go` and `main.go`: with Black to move, `FEN` turns the board by half a circle and swaps the colors, and
`uci` turns a move back only after `position startpos moves`. So every answer for Black names its squares on the turned
board. `uci.turned = black` in the engine file turns each of them back, legal or not.

Short trial again, in the sandbox: 12 positions, 6 passed, and two games against a random player, one for each color.
Verdicts, answers and the moves of the Black game are the same as before the change. No illegal move in the games. Two
illegal moves in the positions, both the engine's own: `h8f8` as Black in a double check (the engine printed `a1c1`), and
`f1b5` as White, leaving the king in check.
