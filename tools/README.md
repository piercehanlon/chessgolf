# Tools

Smaller programs that the site and the results rely on. Run them in the top folder of this repository.

## Size counter

    python3 -I tools/count.py drivers/build.py
    python3 -I tools/test_count.py

`count.py` counts the bytes of source files without their comments, as the rules define size. Each line break counts as
one byte. A data file, such as a network, counts with every byte. Give it all files that an engine needs.

## Second checker

    python3 -I tools/legal_check.py <folder with records/>...

It plays through every record with the rules in `tests/tools/chessrules.py`, which share no code with the marker, and
checks each move of the engine. Its output for each engine is in `results/<engine>/legal-check.txt`. It ends with status 1
if it found an illegal or unclear move. Some engines with a proven tier have unclear entries,
which [results/](../results/README.md) explains. Unpack a record first, as [results/](../results/README.md) shows.

## Second look

    python3 -I tools/second_look.py <result folder> <engine file> <build folder> <driver>

For each invalid result it starts the engine anew, sets up the same position and asks again. The result folder holds the
scorecard and the unpacked `records/`, and is named after the engine. Its output is `second-look.txt`.

## Queue

    python3 -I tools/qualify.py <queue file> <work folder> drivers/engines tests/v1 <marker> <driver>

It runs official tests for a list of engines, one engine name per line, at most two at a time, and then checks every move
again. The work folder needs the builds under `built/`, made with `drivers/build.py`. It waits while the load of the
computer is 15 or more. A line `end` stops it.

## Add tests to results

    python3 -I tools/add_tests.py <file with the new tests> <folder of the new runs> results

When tests are added, each engine takes only the new ones, with `marker test`, into `<new runs>/<engine>/`. This tool puts
their verdicts into the scorecard and their records into `records.tar.xz`. The file's name starts with its tier, such as
`birdie-new.txt`. It prints every engine that failed a new test. The placement is not worked out again, so run the results
table afterwards and look at those engines.

## Results table

    python3 -I tools/table.py tools/claims.json results

It prints one table of all scorecards. With `--json <file>` it also writes `verdicts.json`. `claims.json` holds what was
listed before the tests. `descriptions.txt` holds the text of each engine and the few placements that we corrected by hand.
`setup.json` holds how each engine was built and how many games it was to play.

## Files

| File | Purpose |
| --- | --- |
| [`README.md`](README.md) | What each tool does and how to run it. |
| [`count.py`](count.py) | The size counter. |
| [`test_count.py`](test_count.py) | Tests of the size counter. |
| [`legal_check.py`](legal_check.py) | The second checker of every move. |
| [`second_look.py`](second_look.py) | Asks an engine again about each invalid result. |
| [`qualify.py`](qualify.py) | The queue of official runs. |
| [`add_tests.py`](add_tests.py) | Adds newly made tests to scorecards that exist already. |
| [`table.py`](table.py) | Makes the results table and verdicts.json from the scorecards. |
| [`claims.json`](claims.json) | For each listed engine: claimed tier, size and language before the tests. |
| [`setup.json`](setup.json) | For each official run: the build commands, the compiler, the seed and the largest number of games. |
| [`descriptions.txt`](descriptions.txt) | The text of each engine: a summary, how we checked, and more about the engine. Also the placements corrected by hand. |
| [`p4wn_mate.js`](p4wn_mate.js) | Shows without a web page why p4wn 5k moves its king into check. Run it with the page and a record: node tools/p4wn_mate.js <page> <record>. |
