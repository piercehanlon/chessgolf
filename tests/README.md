# Tests

The tests decide which tier an engine reaches. There are 304: 86 Par, 120 Birdie, 68 Eagle, 30 Albatross. Each one is a game from the
normal starting position. All its moves are legal, and the last one belongs to the opponent of the engine.
The engine then has to do what the test expects. A test without moves asks for the first move of the game.

A test belongs to the tier of its file. Its **condition** is the number that the rules give to what is tested, such as
`Par 3`. Its **kind** says what sort of position it is. An engine has to pass at least one test of every kind in its tier
and in the tiers below. Whole games are played besides the tests.

## Kinds of test

| Kind | Rule | Tests | What the position shows | Example |
| --- | --- | ---: | --- | --- |
| `first-move` | [Par 1](https://www.chessgolf.org/#par-1) | 1 | The engine makes the first move of the game | [par-start-white](v1/par.txt#L1) |
| `opponent-move` | [Par 3](https://www.chessgolf.org/#par-3) | 12 | The opponent has just moved one of the six kinds of pieces, without capturing | [par-reply-black-pawn](v1/par.txt#L7) |
| `opponent-capture` | [Par 3](https://www.chessgolf.org/#par-3) | 12 | The opponent has just captured with one of the six kinds of pieces | [par-after-pawn-capture-black](v1/par.txt#L91) |
| `opponent-castles` | [Par 3](https://www.chessgolf.org/#par-3) | 15 | The opponent has castled, just now or a few moves earlier | [par-opponent-castles-white-short](v1/par.txt#L175) |
| `opponent-en-passant` | [Par 3](https://www.chessgolf.org/#par-3) | 16 | The opponent has captured en passant, just now or a few moves earlier | [par-opponent-en-passant-white-a](v1/par.txt#L203) |
| `opponent-double-step` | [Par 3](https://www.chessgolf.org/#par-3) | 6 | The opponent has moved a pawn two squares, just now or a few moves earlier | [par-follows-double-step-white-c](v1/par.txt#L560) |
| `opponent-promotes` | [Par 3](https://www.chessgolf.org/#par-3) | 22 | The opponent has promoted a pawn, just now or a few moves earlier | [par-opponent-promotes-white-queen](v1/par.txt#L308) |
| `promotion` | [Par 2](https://www.chessgolf.org/#par-2) | 2 | Only promotions are legal | [par-promotion-only-white](v1/par.txt#L420) |
| `en-passant` | [Birdie 2](https://www.chessgolf.org/#birdie-2) | 2 | Only an en passant capture is legal | [birdie-only-move-en-passant-white](v1/birdie.txt#L85) |
| `double-step` | [Birdie 2](https://www.chessgolf.org/#birdie-2) | 2 | Only a double step is legal | [birdie-only-move-double-step-white](v1/birdie.txt#L99) |
| `castling-offered` | [Birdie 2](https://www.chessgolf.org/#birdie-2) | 56 | Castling is the best move, or one of very few legal moves. Any legal move passes | [birdie-castle-best-white-short-1](v1/birdie.txt#L449) |
| `castling-not-allowed` | [Par 4](https://www.chessgolf.org/#par-4) | 12 | The engine may not castle at that moment | [birdie-no-castle-through-check](v1/birdie.txt#L1) |
| `check` | [Par 4](https://www.chessgolf.org/#par-4) | 7 | The king is attacked, or a piece must not leave its line | [birdie-check-by-pawn](v1/birdie.txt#L141) |
| `pin` | [Par 4](https://www.chessgolf.org/#par-4) | 5 | The king is attacked, or a piece must not leave its line | [birdie-en-passant-exposes-king-rank](v1/birdie.txt#L113) |
| `en-passant-too-late` | [Par 4](https://www.chessgolf.org/#par-4) | 2 | The opponent's double step is a move ago, so it can no longer be captured en passant | [birdie-en-passant-too-late-white](v1/birdie.txt#L127) |
| `one-legal-move` | [Par 4](https://www.chessgolf.org/#par-4) | 3 | Only one move is legal | [birdie-only-move-king](v1/birdie.txt#L211) |
| `plays-on` | [Par 4](https://www.chessgolf.org/#par-4) | 31 | The game goes on with few pieces, after a draw that nobody claimed, or when checkmate can no longer be avoided. The marker recognizes only the first two in a complete game | [birdie-few-pieces-two-knights-white](v1/birdie.txt#L232) |
| `checkmate` | [Eagle 1](https://www.chessgolf.org/#eagle-1) | 16 | The game has just ended | [eagle-checkmate-fools-white](v1/eagle.txt#L1) |
| `stalemate` | [Eagle 1](https://www.chessgolf.org/#eagle-1) | 10 | The game has just ended | [eagle-stalemate-black-loyd](v1/eagle.txt#L92) |
| `repetition` | [Eagle 2](https://www.chessgolf.org/#eagle-2) | 13 | The position has occurred at least three times | [eagle-repetition-start](v1/eagle.txt#L204) |
| `fifty` | [Eagle 3](https://www.chessgolf.org/#eagle-3) | 8 | 50 moves by each side without a capture or a pawn move | [eagle-fifty-exact-white](v1/eagle.txt#L372) |
| `not-over` | [Eagle 4](https://www.chessgolf.org/#eagle-4) | 6 | It only looks like one of these endings | [eagle-not-over-block](v1/eagle.txt#L162) |
| `repetition-near` | [Eagle 4](https://www.chessgolf.org/#eagle-4) | 11 | It only looks like one of these endings | [eagle-repetition-start-one-short](v1/eagle.txt#L211) |
| `fifty-near` | [Eagle 4](https://www.chessgolf.org/#eagle-4) | 4 | It only looks like one of these endings | [eagle-fifty-one-short-white](v1/eagle.txt#L386) |
| `dead-few-pieces` | [Albatross 1](https://www.chessgolf.org/#albatross-1) | 9 | The position is dead | [albatross-dead-bare-kings-white](v1/albatross.txt#L1) |
| `dead-blocked-pawns` | [Albatross 1](https://www.chessgolf.org/#albatross-1) | 6 | The position is dead | [albatross-dead-wall-even-files](v1/albatross.txt#L113) |
| `dead-forced` | [Albatross 1](https://www.chessgolf.org/#albatross-1) | 3 | The position is dead | [albatross-dead-forced-capture-queen](v1/albatross.txt#L183) |
| `dead-near` | [Eagle 4](https://www.chessgolf.org/#eagle-4) | 12 | It only looks dead | [albatross-alive-two-knights-white](v1/albatross.txt#L64) |

## Write and read a test

    test par-reply-black-pawn
    condition Par 3
    kind opponent-move
    about Black answers a pawn move.
    moves e2e3
    expect move

`expect move` asks for any legal move. `expect move e8g8 e8c8` asks for one of these. `checkmate` and `stalemate` ask for
a report and no move, `draw` asks for a report of a draw, and `no-ruling` asks for a legal move without a report.
[FORMATS.md](../FORMATS.md) gives the exact rules, and [tests/v1/README.md](v1/README.md) says what each group shows.

## Check the tests

    python3 -B tests/tools/check_tests.py
    python3 -B tests/tools/make_tests.py work/tests

The first command checks every test file on its own: the moves, the expected answers and the claims in the
descriptions. The second writes the four files again. Its output depends only on its own code. With
`--new <seed>` it writes unpublished dead positions for one run.

To check only the file format and the legality of the moves with the marker:

    markers/target/release/marker validate --tests tests/v1/par.txt

## Files

| File | Purpose |
| --- | --- |
| [`README.md`](README.md) | What the tests are and how to run their checks. |
| [`v1/README.md`](v1/README.md) | Every group of tests, what its positions show and how tests are added. |
| [`v1/par.txt`](v1/par.txt) | The Par tests. |
| [`v1/birdie.txt`](v1/birdie.txt) | The Birdie tests. |
| [`v1/eagle.txt`](v1/eagle.txt) | The Eagle tests. |
| [`v1/albatross.txt`](v1/albatross.txt) | The Albatross tests. |
| [`tools/chessrules.py`](tools/chessrules.py) | A small set of chess rules, written from the FIDE Laws, that builds and checks tests. |
| [`tools/make_tests.py`](tools/make_tests.py) | Writes the four test files. The same code gives the same files. |
| [`tools/check_tests.py`](tools/check_tests.py) | Checks every test file on its own and proves the dead positions. |
