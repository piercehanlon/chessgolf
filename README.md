# ChessGolf.org Repository

This same guide exists as one pretty page, with searchable results: <https://piercehanlon.github.io/chessgolf/>

[ChessGolf.org](https://www.chessgolf.org) sorts existing small chess engines into tiers that we define.
This repository holds what stands behind the site: the results, the tests and the programs that ran them.
With it you can check a result or test an engine yourself.

## The tiers

| Tier | In short |
| --- | --- |
| Par | Plays legal moves and follows what the opponent does |
| Birdie | Also plays every kind of legal move, including castling and en passant |
| Eagle | Also reports checkmate, stalemate, a draw by repetition and a draw by the 50-move rule |
| Albatross | Also recognizes dead positions, where neither side can ever give checkmate |
| Bogey (disqualified) | Made an illegal move, stopped although it had a legal move, or kept moving after checkmate or stalemate. An engine that only resigns also counts |

The [rules](rules/1.1/rules.md) define each tier. An engine is **proven** in a tier when it meets the conditions in
our tests. An engine that does something invalid, such as an illegal move or a wrong ruling, has an **invalid result**.

## What is here

| Folder | Content |
| --- | --- |
| [results/](results/README.md) | One folder for each of the 101 tested engines, with its scorecard and every record |
| [tests/](tests/README.md) | The 304 test positions and the programs that make and check them |
| [drivers/](drivers/README.md) | What builds, isolates and runs an engine and passes its moves on |
| [tools/](tools/README.md) | The size counter, the second checker, the queue, new tests and the results table |
| [markers/](markers/README.md) | The marker, which runs the tests and games and writes the scorecard |
| [rules/](rules/README.md) | The locked text of the rules, version 1.1 |

[FORMATS.md](FORMATS.md) describes how the parts talk to each other. The source code of outside engines is not here.
It belongs to its authors, and [drivers/sources.json](drivers/sources.json) says where each saved copy came from.

## How the parts fit

    marker  <- lines of text ->  driver  <- whatever the engine speaks ->  engine

The marker reads a test file, asks the driver to set up each position and judges the answers. It then plays whole games.
It writes a scorecard. A second program checks every move again.

To go from an engine's source to a scorecard, follow the
[walkthrough](drivers/README.md#from-source-to-scorecard).

## What you need

Linux, Python 3, Rust with Cargo, and bubblewrap, which isolates engines. Some engines need further compilers or
interpreters, which their engine files name. The MIT license covers everything here, see [LICENSE](LICENSE).
Please report errors and suggest engines in the [issues](https://github.com/piercehanlon/chessgolf/issues).

## Files

| File | Purpose |
| --- | --- |
| [`README.md`](README.md) | This guide in short. |
| [`index.html`](index.html) | The guide as one page, with the searchable results. It loads nothing else. |
| [`LICENSE`](LICENSE) | The MIT license, which covers everything in the repository. |
| [`FORMATS.md`](FORMATS.md) | How marker, drivers, tests, verdicts and scorecards fit together. |
| [`.gitignore`](.gitignore) | Keeps build output and working folders out of the repository. |
| [`.nojekyll`](.nojekyll) | Tells GitHub Pages to serve the files as they are. |

This folder is filled by a script from our working files. Changes made here are overwritten, so please propose them in the [issues](https://github.com/piercehanlon/chessgolf/issues).

MIT license.
