# Markers

The **marker** runs a chess engine through its driver. It checks every move against the FIDE Laws of Chess, runs the tier
tests, plays whole games and writes a **scorecard**. It uses only the Rust standard library.

## Build

    cargo build --release --manifest-path markers/Cargo.toml

The program is `markers/target/release/marker`.

## Commands

    marker validate --tests <file>
    marker test  --driver <command> --tests <file> --out <folder>
    marker play  --white <player> --black <player> [--out <folder>]
    marker check --driver <command> --tests-dir <folder> --games <n> --out <folder>

| Command | What it does |
| --- | --- |
| `validate` | Checks a test file without an engine |
| `test` | Runs one test file and writes `tests.json` and the records |
| `play` | Plays one game between two drivers or built-in players |
| `check` | Runs all tiers and then whole games, and writes the scorecard. This is the official run |

An official run uses `check` with `--games 20`, which means 20 plain and 20 random games, `--max-games 60` and
`--seed 1`. The options are listed in the reference below.

## Read a scorecard

The scorecard is a JSON file, described in [FORMATS.md](../FORMATS.md) section 6.

| Part | What it says |
| --- | --- |
| `engine` | Name, checksum of the source, size, counted files and build commands |
| `versions` | Versions of the rules, tests, marker and driver |
| `tests` | For each test: verdict, answer, reason and record |
| `games` | Games played, clean games and what was seen in them |
| `tier` | `placed`, the tier `tested`, the `reasons` against a higher tier, what is `missing`, and the invalid results |

`tier.placed` is `proven` with the tier in `tier.tested`, `bogey`, or `claim` if nothing is proven.
`mistakes` lists the illegal moves and stops that make an engine a Bogey. A test verdict is `passed`, `failed`, `left out`,
`too slow`, `not testable`, `unreadable`, `not applicable` or `not run`.

## Check the marker

    cargo test --manifest-path markers/Cargo.toml
    python3 -I -B markers/fakes/selftest.py
    python3 -I -B markers/fakes/run.py markers/target/release/marker tests/v1 --jobs 4

The fakes are engines that go wrong in known ways. `run.py` runs the marker against each of them and compares the verdicts
with `expected.json`. It takes a long time.

## Files

| File | Purpose |
| --- | --- |
| [`README.md`](README.md) | How to build and run the marker. |
| [`Cargo.toml`](Cargo.toml) | The build description of the marker. |
| [`Cargo.lock`](Cargo.lock) | The locked versions; the marker has no dependencies. |
| [`src/main.rs`](src/main.rs) | The commands and their options. |
| [`src/check.rs`](src/check.rs) | Tier tests and whole games for one engine, and its scorecard. |
| [`src/testfile.rs`](src/testfile.rs) | Reads test files and checks that each test is true. |
| [`src/testrun.rs`](src/testrun.rs) | Runs tests through a driver and gives verdicts. |
| [`src/play.rs`](src/play.rs) | One whole game with every move checked. |
| [`src/games.rs`](src/games.rs) | What the games showed, taken together. |
| [`src/runner.rs`](src/runner.rs) | The opponent of added games that drives its pawns forward. |
| [`src/answer.rs`](src/answer.rs) | What one answer of an engine means. |
| [`src/moves.rs`](src/moves.rs) | Reads the text of a move and says what is wrong with it. |
| [`src/referee.rs`](src/referee.rs) | What is true in a position. |
| [`src/kinds.rs`](src/kinds.rs) | The kinds of test, and which of them a turn in a game is. |
| [`src/tier.rs`](src/tier.rs) | From verdicts and games to a tier. |
| [`src/scorecard.rs`](src/scorecard.rs) | Writes the scorecard. |
| [`src/inputs.rs`](src/inputs.rs) | Reads the build record, the engine file and the review. |
| [`src/driver.rs`](src/driver.rs) | The connection to one driver: deadlines, records and limits. |
| [`src/json.rs`](src/json.rs) | A small JSON writer and reader. |
| [`src/fake.rs`](src/fake.rs) | Scripted drivers for the unit tests. |
| [`src/rules/mod.rs`](src/rules/mod.rs) | The chess rules of the marker: board, FEN and legal moves. |
| [`src/rules/movegen.rs`](src/rules/movegen.rs) | Attacks and legal move generation. |
| [`src/rules/game.rs`](src/rules/game.rs) | Game state and draw rules. |
| [`src/rules/mate.rs`](src/rules/mate.rs) | Dead positions and possible checkmate. |
| [`src/rules/tests.rs`](src/rules/tests.rs) | Tests of the rules. |
| [`fakes/fake.py`](fakes/fake.py) | Engines that go wrong in known ways. |
| [`fakes/run.py`](fakes/run.py) | Runs a marker against every fake and compares the verdicts. |
| [`fakes/expected.json`](fakes/expected.json) | The verdict that each fake must get. |
| [`fakes/selftest.py`](fakes/selftest.py) | Checks the fake engines on their own. |

## Reference

The marker runs a chess engine through its driver. It checks every move against the FIDE rules, runs the tier tests, plays
whole games and writes a scorecard.

[FORMATS.md](../FORMATS.md) describes the messages, the file formats and how verdicts and tiers are decided. The
[rules](../rules/1.1/rules.md) say what an engine must do. This page only says how to run the marker.

It uses the Rust standard library only and runs on Linux. MIT license.

### Build and test

    cargo build --release
    cargo test

The program is `marker`, in the `release` folder of the Cargo target directory.

### Commands

    marker validate --tests <file>
    marker test  --driver <cmd> --tests <file> --out <dir>
    marker play  --white <player> --black <player> [--out <dir>]
    marker check --driver <cmd> --tests-dir <dir> --games <n> --out <dir>

A command such as `<cmd>` is split into words, and quotes are honored. No shell runs it.

`test`, `play` and `check` take these times in milliseconds:

| Option | Default | Meaning |
| --- | --- | --- |
| `--movetime` | 1000 | The time that `go` asks the engine to use |
| `--start-timeout` | 60000 | The most that the marker waits for a driver to start |

`--answer-limit <seconds>` sets the most that the marker waits for one answer. The default is 60, as the rules say. It exists
only for trying out the marker. A result made with another value does not count: the marker prints a warning, and the
scorecard names the value as `answer_limit` under `versions`. The marker passes the same option on to the driver.
The long `go movetime` for an engine that cannot keep to a time
shrinks or grows with it.

A driver that does not start is tried once more. A start that takes more than 10 seconds is noted in the record.

#### validate

Checks a test file without an engine. The ids must be unique, the kinds known and the moves legal. The expected answer must
fit the position. A test that expects a move needs a position with no ending or draw to report. The command warns of any
test that it cannot decide.

#### test

Runs one test file. It writes `tests.json` and a record of every run. The tier in `tests.json` comes from the name of the
file, such as `par.txt`. The exit status is 0 only when every test passed.

#### play

Plays one game. A `<player>` is a driver command or a built-in player: `random:<seed>`, `plain:<seed>`, or `eager:<seed>`,
which plays at random but prefers en passant, promotions, castling and double steps beside an enemy pawn. `check` uses the
eager player in every second random game. It
prints the moves, the result and what each side showed. With `--out`, it also writes the records.

#### check

Runs the tests of every tier, then whole games. It writes `<name>.json` and the records, and prints where the engine was
placed. `albatross-new.txt` is run with the Albatross tests if it is in the tests folder.

| Option | Meaning |
| --- | --- |
| `--games <n>` | Play n plain games and n random games first |
| `--max-games <n>` | The most games in all. The default is 60 |
| `--seed <n>` | Sets the built-in players. The default is 1 |
| `--jobs <n>` | Tests, then games, that run at the same time. The default is 1 |
| `--stop-early yes` | Leave out what remains once the engine is a Bogey. The default is a full run |

The colors take turns. An engine that plays only one color plays every game with it. More games follow, four at a time and
half of them plain, until a test or a game has shown the engine moving all six kinds of pieces, castling on both sides and
making a double step. An engine that cannot be set up, or that refused a move of its own side or stopped after a draw
reported during entry, also gets more games while a Par or Birdie test that it cannot run has a kind that no game has
shown. When that is the only reason left, the added games are random ones.

While `opponent-promotes` or `opponent-en-passant` is one of those missing kinds, every second random game among the added
ones has a pawn-running opponent, in both colors; the record calls it a `pawn game`. Which games these are depends only on
the game number and on the kinds that were missing when the step started. The first games stay as they are.

This opponent looks a few moves ahead so that its pawns get through. It promotes to any of the four pieces or captures en
passant when it can. Otherwise it searches three half-moves ahead, and after that captures and promotions, and scores
material, how far its own pawns have come, and checkmate. While it has a pawn, it does not give checkmate at once if
another move leaves it clearly winning. While `opponent-en-passant` is missing, it also likes to keep a pawn on its fifth rank. It searches a
limited number of positions, not for a limited time, so its moves are the same on every machine.

`tier.reasons` lists only what stands against the first tier that is not proven. So an engine that is a claim has no reasons
for Birdie, Eagle or Albatross, even where something is missing there as well. The verdicts of those tests are in `tests`,
and `tier.missing` holds the pieces and special moves of every tier.

Each job has its own driver, and the scorecard keeps the same order. Only the measured times may differ. No other turn
runs while an engine is asked a second time, except after checkmate or stalemate, where no move is owed. The time limits
stay the same, so use no more jobs than there are free processors. Use one job if copies of the engine could disturb
each other through files or ports.

The marker does not measure the engine. It copies these facts into the scorecard when they are given:

| Option | Meaning |
| --- | --- |
| `--engine <file>` | The engine file. It gives the name, the checksum of the saved file and the words read as rulings |
| `--build <file>` | The record of the build. It gives the size, the counted files and settings, the build commands, and the checksums of the engine file and its family profile |
| `--review <file>` | The review of the engine |
| `--name`, `--sha256`, `--size`, `--language`, `--claimed`, `--driver-version` | Single facts |

The build record must be of the same engine, and a `--size` must agree with it. A kept file that is neither counted nor built
is warned of, on the screen and in `records/build.txt`. A review is refused if it names another engine, holds an unknown
answer, or gives an author's claim without a quotation or a place.

### Choices that the marker makes

FORMATS.md leaves some details open. The marker decides them like this:

- In a game, "a few moves earlier" means one of the opponent's last four moves.
- In a game, "few pieces" means six or fewer.
- A failed test is run a second time. From that run, only illegal moves and wrong rulings are added to the result.
- A tier can be proven only when all the planned games were played. Games left out by `--stop-early` are not planned.

### Kinds that games do not show

The marker cannot recognize these test positions as their own kind if they come up in a game. A unit test keeps the list:

- `birdie-mate-next-*` (`plays-on`): seeing that every legal move allows checkmate at once would need a search.
- `eagle-not-over-quiet`, `eagle-not-over-promotion` (`not-over`): the king can move, or more than two moves are legal.
- `eagle-repetition-side-to-move` (`repetition-near`): the pieces stood there three times, but not with the same side to
  move each time.
- `eagle-repetition-promoted-white`, `eagle-repetition-promoted-black` (`repetition-near`): the position occurred twice
  with a pawn where the new queen stands now.
- `albatross-alive-lone-pawn`, `albatross-alive-wall-knight`, `albatross-alive-capture-is-a-choice` (`dead-near`): only
  positions without pawns, rooks and queens, or with locked pawns and bishops, count as looking dead.

### Limits

- During games, a dead position is found from the material, from a forced line in which every move leads to a draw by
  material or stalemate, or by a search when at most three pieces remain or the pawns are locked. Other dead positions play
  on.
- When a refused move names no square (`info string fault refused`), the marker cannot tell whose move it was, and the
  stop stays.
- The marker stops the driver's process group. It cannot stop a process that leaves the group, and it cannot clean up if it
  is killed itself.
- Rating strength is not built yet, so `strength` is `null`.
