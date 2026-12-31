# Drivers

A **driver** starts one engine and translates messages between it and the marker. It knows no chess. It never refuses,
corrects or chooses a move. There is one program for all engines, `driver`. What differs from engine to engine is written
in its **engine file**, `drivers/engines/<name>.engine`.

## Build the driver

    cargo build --release --manifest-path drivers/Cargo.toml

The program is `drivers/target/release/driver`. It needs bubblewrap, prlimit and Python 3.

## Engine files and families

An engine file has one `key = value` on each line, and a line that starts with `#` is a comment. It names the saved
source and its checksum, the files that count toward the size, the build command, the run command and how the engine
speaks. It can name a **family**, a file in `drivers/families/` with what the engines of one language or machine share.
The engine file's lines replace the family's lines with the same key.

| Family | Engines | Connection | File |
| --- | ---: | --- | --- |
| 6502 machine code | 2 | `text` | [6502.family](families/6502.family) |
| C | 32 | set by each engine | [c.family](families/c.family) |
| C++ | 16 | `uci` | [cpp.family](families/cpp.family) |
| C# | 5 | `uci` | [csharp.family](families/csharp.family) |
| Forth | 1 | `text` | [forth.family](families/forth.family) |
| Go | 1 | `uci` | [go.family](families/go.family) |
| Java | 1 | `text` | [java.family](families/java.family) |
| Lua | 1 | `text` | [lua.family](families/lua.family) |
| PostScript | 2 | `text` | [postscript.family](families/postscript.family) |
| Python | 6 | `uci` | [python.family](families/python.family) |
| Regular expressions | 1 | `text` | [regex.family](families/regex.family) |
| Rust | 2 | `uci` | [rust.family](families/rust.family) |
| sed | 1 | `text` | [sed.family](families/sed.family) |
| Web page | 11 | `web` | [web.family](families/web.family) |
| 16-bit x86 (DOS or boot sector) | 10 | `text` | [x86-16.family](families/x86-16.family) |
| x86-64 machine code for Linux | 2 | `uci` | [x86-64.family](families/x86-64.family) |
| Z80 machine code (ZX81 with 1 KB) | 2 | `text` | [z80.family](families/z80.family) |

7 engine files name no family.

## From source to scorecard

This walkthrough takes Kanon-, one of our engines, from its published source to a scorecard. Run every command in the
top folder of this repository. It needs gcc. The marker takes the longest, mostly because Kanon- prints nothing
after checkmate or stalemate and the marker waits each time.

    cargo build --release --manifest-path drivers/Cargo.toml
    cargo build --release --manifest-path markers/Cargo.toml
    mkdir -p work/src work/run
    curl -fsSL -o work/src/kanon.c https://github.com/piercehanlon/kanon/raw/main/kanon-minus-494.c
    sha256sum work/src/kanon.c
    grep sha256 drivers/engines/kanon-minus.engine
    python3 -I tools/count.py work/src/kanon.c
    bash drivers/isolate.sh --dir work/src -- gcc -std=gnu89 -O2 -w -o kanon kanon.c
    cp work/src/kanon work/run/
    markers/target/release/marker check --driver "drivers/target/release/driver drivers/engines/kanon-minus.engine --dir work/run" --engine drivers/engines/kanon-minus.engine --tests-dir tests/v1 --games 20 --seed 1 --jobs 3 --max-games 60 --size 494 --language C --claimed Birdie --out work/scorecard
    python3 -I tools/legal_check.py work/scorecard
    python3 -I -c "import json; print(json.load(open('work/scorecard/kanon.json'))['tier']['placed'], json.load(open('work/scorecard/kanon.json'))['tier']['tested'])"

The run of 31 December 2026 took about 51 minutes on a shared computer and printed this. Times and the slowest move differ from run to run.

    $ cargo build --release --manifest-path drivers/Cargo.toml
       Compiling chess-golf-drivers v0.1.0 (<repository>/drivers)
        Finished `release` profile [optimized] target(s) in 2.77s
    $ cargo build --release --manifest-path markers/Cargo.toml
       Compiling chess-golf-marker v0.1.0 (<repository>/markers)
        Finished `release` profile [optimized] target(s) in 4.76s
    $ mkdir -p work/src work/run
    $ curl -fsSL -o work/src/kanon.c https://github.com/piercehanlon/kanon/raw/main/kanon-minus-494.c
    $ sha256sum work/src/kanon.c
    d3f82b95560225b362829339a84f4d024c59daaa44666e2de140e6bdddf17c90  work/src/kanon.c
    $ grep sha256 drivers/engines/kanon-minus.engine
    sha256 = d3f82b95560225b362829339a84f4d024c59daaa44666e2de140e6bdddf17c90
    $ python3 -I tools/count.py work/src/kanon.c
        494 without comments,     494 whole,    493 not blank  work/src/kanon.c
    $ bash drivers/isolate.sh --dir work/src -- gcc -std=gnu89 -O2 -w -o kanon kanon.c
    /usr/bin/x86_64-linux-gnu-ld.bfd: /tmp/ccn0oYAj.o: in function `main':
    kanon.c:(.text.startup+0x53): warning: the `gets' function is dangerous and should not be used.
    $ cp work/src/kanon work/run/
    $ markers/target/release/marker check --driver "drivers/target/release/driver drivers/engines/kanon-minus.engine --dir work/run" --engine drivers/engines/kanon-minus.engine --tests-dir tests/v1 --games 20 --seed 1 --jobs 3 --max-games 60 --size 494 --language C --claimed Birdie --out work/scorecard
    placed: proven, tested tier: Birdie
    $ python3 -I tools/legal_check.py work/scorecard
    scorecard no illegal move. 0 | albatross: 48 legal moves, 0 without a move, 0 asked after the end; birdie: 120 legal moves, 0 without a move, 0 asked after the end; eagle: 63 legal moves, 104 without a move, 104 asked after the end; game: 5478 legal moves, 4 without a move, 4 asked after the end; par: 86 legal moves, 0 without a move, 0 asked after the end
    $ python3 -I -c "import json; print(json.load(open('work/scorecard/kanon.json'))['tier']['placed'], json.load(open('work/scorecard/kanon.json'))['tier']['tested'])"
    proven Birdie

The official run of Kanon- is in [results/kanon-minus/](../results/kanon-minus/). Its scorecard was renamed from `kanon.json`,
after the engine's `name`, to the name of its folder.

## Write an engine file

1. Read the engine's source, build files and scripts for harmful behavior before you run anything.
2. Copy the engine file of an engine that speaks the same way. Set `name`, `title` and `family`.
3. Set `connection`: `uci`, `xboard`, `text` for typed programs, or `web` for saved pages.
4. Add a `count` line for every source file that counts, `extra` for files that the build needs and that do not count,
   and `keep` for what the engine runs with.
5. Add `build` and `run`. Every build option outside a short list needs a `setting` or `free-setting` line.
6. For a `text` engine, say how it takes a move and prints one: `text.type`, `text.move` or `text.board`.

[FORMATS.md](../FORMATS.md) section 3 lists the keys, and the reference below explains every setting.

## Isolation

`drivers/isolate.sh` runs every build and every engine with bubblewrap: no network, no home folder, a cleared
environment, a private `/tmp`, and limits on memory, processes, file size and time. The engine can write only in a copy
of its run folder. Add-on libraries of the system are hidden. Run `bash drivers/isolate.sh` to see its options.

## Add an engine

1. Keep an unmodified copy of its source. Add its address, size and checksum to `drivers/sources.json`
   under `downloads`, and its name and page under `engines`.
2. Write `drivers/checks/<name>.md`. It records who read which files, by checksum, and ends with `Result: may run`.
3. Write `drivers/engines/<name>.engine`.
4. Build it: `python3 -I drivers/build.py drivers/engines/<name>.engine --archive <saved copies> --out work/<name>`.
   This also counts the size and writes `work/<name>.json`, the record of the build.
5. Test it with the marker, as in [markers/](../markers/README.md).

## Check the drivers

    cargo test --manifest-path drivers/Cargo.toml

The tests use stand-in engines that know no chess. The tests of web pages also need Node and Playwright, see the
reference below. The files in `drivers/engines/` describe engines whose source you have to get from their authors.

## Files

| File | Purpose |
| --- | --- |
| [`README.md`](README.md) | How drivers work, with the reference of all settings. |
| [`sources.json`](sources.json) | Where each engine comes from: page, address, version, date, size and checksum. |
| [`Cargo.toml`](Cargo.toml) | The build description of the driver. |
| [`Cargo.lock`](Cargo.lock) | The locked versions; the driver has no dependencies. |
| [`build.py`](build.py) | Builds one engine from its saved copy in the sandbox and records the counted size. |
| [`isolate.sh`](isolate.sh) | Runs one command without network or home folder, with limits. |
| [`engines/*.engine`](engines/) (103) | One engine file for each engine: source, counted files, build, run and connection. |
| [`families/*.family`](families/) (17) | What the engines of one language or machine share. |
| [`checks/*.md`](checks/) (101) | Safety records: who read which source files before they were run, and what was found. |
| [`src/main.rs`](src/main.rs) | Starts the driver and carries messages between the marker and one engine. |
| [`src/config.rs`](src/config.rs) | Reads engine files and family files. |
| [`src/link.rs`](src/link.rs) | The two pipes: lines from the marker and bytes from the engine. |
| [`src/board.rs`](src/board.rs) | Reads printed boards and compares two of them. |
| [`src/notation.rs`](src/notation.rs) | Translates what an engine writes in place of its move. |
| [`src/pattern.rs`](src/pattern.rs) | Line patterns and the written forms of a move. |
| [`src/runcopy.rs`](src/runcopy.rs) | Gives each start of an engine its own copy of the run folder. |
| [`src/conn/mod.rs`](src/conn/mod.rs) | What the kinds of connection share. |
| [`src/conn/uci.rs`](src/conn/uci.rs) | UCI engines, and the web bridge, which speaks the same messages. |
| [`src/conn/xboard.rs`](src/conn/xboard.rs) | XBoard (WinBoard) engines, protocols 1 and 2. |
| [`src/conn/text.rs`](src/conn/text.rs) | Engines that are typed at and print text. |
| [`web/web.mjs`](web/web.mjs) | Plays a saved web page in a headless browser by clicking squares. |
| [`web/shape.mjs`](web/shape.mjs) | Tells which move two boards of a web page show. |
| [`web/jquery-stand-in.js`](web/jquery-stand-in.js) | The few jQuery calls that one saved page needs to show its board. |
| [`java/AppletHost.java`](java/AppletHost.java) | Runs a Java applet without a screen: clicks squares and reads the picture. |
| [`java/Stage.java`](java/Stage.java) | Gives a built applet our picture to draw into. |
| [`java/make.sh`](java/make.sh) | Builds the applet engine and its host. |
| [`csharp-bot/Host.cs`](csharp-bot/Host.cs) | A UCI host for bots of the Chess-Challenge framework. It holds no chess. |
| [`csharp-bot/Host.csproj`](csharp-bot/Host.csproj) | The project file for such a bot. |
| [`emulator/README.md`](emulator/README.md) | The emulator for programs of old machines. |
| [`emulator/main.rs`](emulator/main.rs) | Runs one machine program and turns lines into keys and the screen into lines. |
| [`emulator/cpu.rs`](emulator/cpu.rs) | What a processor core and a machine offer each other. |
| [`emulator/mos6502.rs`](emulator/mos6502.rs) | The 6502 processor. |
| [`emulator/z80.rs`](emulator/z80.rs) | The documented instructions of the Z80. |
| [`emulator/zx81.rs`](emulator/zx81.rs) | A ZX81 with 1 KB of memory, without its ROM. |
| [`emulator/machine.rs`](emulator/machine.rs) | Memory and the few devices of the other machines. |
| [`emulator/console.rs`](emulator/console.rs) | Turns typed lines into keys and the screen into lines. |
| [`emulator/options.rs`](emulator/options.rs) | The command line of the emulator. |
| [`emulator/asm6502.rs`](emulator/asm6502.rs) | A small assembler for the 6502. |
| [`emulator/step_test.rs`](emulator/step_test.rs) | Runs single instructions for the processor tests. |
| [`emulator/pc16.py`](emulator/pc16.py) | Runs a DOS .com file or a boot sector on the Unicorn processor emulator. |
| [`emulator/tasm.inc`](emulator/tasm.inc) | Lets nasm read TASM directives. It adds no code. |
| [`emulator/make.sh`](emulator/make.sh) | Builds the emulator and the assembler. |
| [`emulator/tests/cpu_reference.py`](emulator/tests/cpu_reference.py) | Compares the 6502 with a second reading of its documentation. |
| [`emulator/tests/z80_reference.py`](emulator/tests/z80_reference.py) | Compares the Z80 with a second reading of its documentation. |
| [`emulator/tests/z80_x86_flags.py`](emulator/tests/z80_x86_flags.py) | Compares the Z80 arithmetic with an x86 processor. |
| [`emulator/tests/pc16_calls.py`](emulator/tests/pc16_calls.py) | Tests the DOS and BIOS calls of pc16.py. |
| [`x86-64/avx512run.c`](x86-64/avx512run.c) | Runs a small program that uses AVX-512 on a processor without it. |
| [`tests/build.rs`](tests/build.rs) | Tests of build.py: it refuses without a safety record and unpacks safely. |
| [`tests/connections.rs`](tests/connections.rs) | Each connection with stand-in engines. |
| [`tests/families.rs`](tests/families.rs) | Runs the family checks on a stand-in. |
| [`tests/isolation.rs`](tests/isolation.rs) | What a build or a run can and cannot reach. |
| [`tests/runcopy.rs`](tests/runcopy.rs) | Each start has its own copy of the run folder. |
| [`tests/common/mod.rs`](tests/common/mod.rs) | What the tests share: it plays the part of the marker. |
| [`tests/shapes.mjs`](tests/shapes.mjs) | Runs shapes.txt through the web bridge. |
| [`tests/shapes.txt`](tests/shapes.txt) | Board changes and the move that each shows. |
| [`tests/pilot-settings.txt`](tests/pilot-settings.txt) | The settings of the first six engines, to check that families changed nothing. |
| [`tests/fakes/*`](tests/fakes/) (3) | Stand-in engines and pages for the tests. They know no chess. |
| [`tests/families/**`](tests/families/) (43) | The check of each family, with a small stand-in in its language. |

## Reference

A driver starts one engine and translates messages between it and the marker.
It knows no chess. [FORMATS.md](../FORMATS.md) describes the messages (section 1),
what a driver may not do (section 2) and the engine files (section 3). This page
covers the options and settings of the drivers, and how engines are built and
isolated.

MIT licensed. The engines belong to their authors and are not included.

### Use

    cargo build --release
    python3 -I build.py engines/<name>.engine --archive <saved copies> --out <new run folder>
    driver engines/<name>.engine --dir <new folder>

| Option of `driver` | Meaning |
| --- | --- |
| `--dir <folder>` | The run folder. The engine works in a copy of it |
| `--ro <folder>` | Also show this folder to the engine, read only. It can be repeated |
| `--path <folder>` | Put this folder first in `PATH`. It can be repeated |
| `--setenv NAME=VALUE` | Set a variable for the engine |
| `--timeout <seconds>` | Stop the engine after this long (3600) |
| `--memory <MB>` | Use this memory limit in place of the one in the engine file. 0 lifts the limit |
| `--answer-limit <seconds>` | The whole time for an answer that owes a move after a ruling (60). Only for tests |
| `--no-isolate` | Run without the sandbox. Only for the tests with stand-in engines |

The driver finds `isolate.sh` and `web/` in the folder it was built from. Set
`CHESSGOLF_DRIVERS` to use another folder.

### A fresh copy for each start

At every start of the engine the driver
copies the run folder to a new private folder, `chessgolf-run-<process>-<number>`
in `TMPDIR` or `/tmp`, and runs the engine there. The run folder is not changed.
The copy is removed when the engine is stopped, and when the driver is told to
`quit` or its input closes. A driver that is killed leaves its copy behind.

A run folder with a link that leads outside it, or with a special file, is
refused. A copy takes time and, where `/tmp` is in memory, memory in proportion
to the folder.

### What every connection does

- A line without an end is sent on after a short quiet.
- Control characters that a screen does not show, such as NUL and bell, are left
  out of what is read as a move, a sign or a ruling. Tab, the line ends,
  backspace and escape sequences are not among them. The `raw` line keeps them.
- The line with which our emulators report their cycle limit (`emulator: no key
  was asked for in ...` or `emulator: no input was asked for in ...`) sets only
  our time limit. An engine that ends with it is treated as one that has not
  answered: the driver waits for `stop` and sends no `fault`.
- Terminal control sequences are ignored when a line is matched against a
  pattern.
- When more than one move is entered at once, what the engine prints about all
  but the last is sent on as raw lines only, and the driver enters the last one
  after a `ping` answer, a prompt, the answer to `xboard.sync` or else 2 quiet
  seconds, so an engine that gives no such sign and prints later than that can
  still have an old result counted.
- A score counts until the next line with another score. The driver knows a
  score line by the word `score` in a UCI `info` line, or by the four numbers
  that start a line of XBoard thinking output.
- A prompt of a text engine ends an answer that has a ruling or a score but no
  move.
- A line board that stays half printed for 5 seconds is a `limit`. A screen on
  which squares were not drawn again is read as it then shows.
- After a ruling the driver waits for a move until `stop`, or for 60 seconds, as
  FORMATS.md says. An engine that may still be thinking then is stopped (UCI) or
  started afresh.
- A turn that ends with `fault`, `limit` or `change` is over. The next
  `ucinewgame` starts the engine again.
- `quit`, or `ucinewgame` during a turn, stops waiting.
- After 20,000 lines or 4 MB between two commands, or a line over 64 KB, the
  driver says so once and shows no more lines of that turn, except the first
  line of each ruling. It still reads them, so a later move is passed on. If the
  engine still floods at the next command after a turn without an answer, it is
  stopped and started again.

### Engine file keys

Besides the keys in FORMATS.md, values are used as written, without quotes. A
key with an empty value is present and stands for an empty line.

#### Family profiles

`families/<name>.family` holds what the engines of one language or machine
share: build and start commands, limits, the connection and how to read the
screen. `family = <name>` in an engine file applies it, and each key that the
engine file has replaces the family's lines for that key. FORMATS.md, section 3,
says what a family file may not hold. The driver looks for `families/` beside
`isolate.sh`, so `CHESSGOLF_DRIVERS` moves it too.

#### Tools and host folders

`tool = <name>` shows the folder `$CHESSGOLF_TOOLS/<name>` as `/tools/<name>`,
so no path of this computer is written into an engine or family file. Set
`CHESSGOLF_TOOLS` for `build.py` and for the driver. `host` and `read-only` are
in FORMATS.md, section 3.

**Family checks.** `python3 -I -B tests/families/check.py <driver> <engine
file>` runs an engine or stand-in through the driver and the sandbox and checks
moves, faults, two copies, limits, leftovers, network and home folder.
[tests/families](tests/families/README.md) says how a stand-in behaves.

#### uci

| Key | Meaning |
| --- | --- |
| `uci.send` | A line to send after `uciok`, such as `setoption`. It can be repeated |

| `uci.go` | A line sent in place of `go movetime <ms>`, with `{movetime}` as the only placeholder, such as `go wtime {movetime} btime {movetime}` for an engine that waits for a clock. A `go` line with a clock is left as it is |
| `uci.turned` | `white` or `black`, for an engine that names the squares for this color as seen from the other side. Every answer for this color that begins with two squares is turned by half a circle, whether the move is allowed or not. Other text is passed on as it is |

The `position` and `go` lines are otherwise passed on as they are. With `promo.name = no`,
the letter of the new piece is left out of the moves. The move is the first word
after `bestmove`, with any marks that follow it.

#### xboard

The driver sends `xboard` and `protover 2`. An engine that sends no `feature`
line is treated as protocol 1. Both sides' moves are entered in `force` mode,
and `go` asks for a move. The move is what follows `move` or `My move is:`, or
a move number and `...`. `@@@@` is an empty move. A move is refused by an
`Error` line that ends with a move just sent, and by a line that starts with
`Illegal move` and either names such a move or names nothing, when nothing but
moves was sent since. A refusal that names no move and comes after `ping`, `st`
or `go` was sent is only shown.

| Key | Meaning |
| --- | --- |
| `xboard.wait` | Milliseconds to wait for `feature` lines (1000) |
| `xboard.sync` | A line that the engine answers by naming it, used in place of `ping`. It must not be a move |
| `xboard.promotion` | `upper` to send `e7e8N` in place of `e7e8n` |
| `xboard.level` | `no` to leave out the `level` command |
| `xboard.move` | A pattern for the move line, for engines with other words |

`clock = yes` sends `st`, or `level`, `time` and `otim`, from what `go` gives.
`st` counts whole seconds, rounded up, and the wait after a ruling covers them.

#### text

For engines that are typed at. A pattern matches a whole line, `*` stands for
any text and `{move}` for a move. `{move}` looks for the shape of a move in a
common notation, or for one of the author's signs. If the other words of the
pattern are there but no move is, the text in that place is passed on.

| Key | Meaning |
| --- | --- |
| `text.new` | A line to type at the start of a game. It can be repeated |
| `text.position` | With `needs = fen`, the line typed before each move, with `{fen}` for the position. `text.go` follows it, if there is one |
| `text.start-wait` | Seconds to wait for the first board (5), at most 60 |
| `text.type` | How to type a move, from `{from}`, `{to}` and `{promo}` |
| `text.promo.q`, `.r`, `.b`, `.n` | What `{promo}` becomes (the letter itself) |
| `text.go` | The line that makes the engine move. Without it, the engine replies to each move by itself |
| `text.one-piece` | For an engine that moves one piece at a time, how to type an entry that another one of the same turn follows, such as `+{from}{to}`. Castling is then typed as the king and the rook, also to finish the engine's own, and en passant as the pawn onto the captured one and then forward. It needs `text.go` |
| `text.white` | The line that makes a self-replying engine start as White |
| `text.quit` | The line that closes the engine |
| `text.move` | A pattern with `{move}` for the engine's move |
| `text.prompt` | A pattern that shows the engine is ready for typing. A prompt printed more than 100 ms after a move can join the next line, so a `text.move` pattern may need to start with `*` |
| `text.reject` | A pattern that means a move was not taken. It can be repeated |
| `text.board` | `rows` or `cells`, to read printed boards |

The engine needs `text.board` or `text.move`. A new game restarts the program.
An engine without `text.go` cannot take both sides' moves.

With `needs = fen`, the program is not restarted for each turn. A printed move
(`text.move`) is read as usual. A printed board can be read only if the engine
shows the board after the `text.position` line and `text.go` then makes it move:
its answer is compared with that board.

`text.board = rows` reads eight lines in a row, rank 8 first:

| Key | Meaning |
| --- | --- |
| `text.row` | One line, with `?` for each of the eight squares (`????????`). A `*` at the start or end allows any text there, such as a rank number or the last move. With a `*` at the end, only a whole line is read. Blanks at the end of a line are ignored |
| `text.flipped` | `yes` if Black is at the bottom |

`text.board = cells` reads boards drawn with cursor positions, `ESC[row;columnH`:

| Key | Meaning |
| --- | --- |
| `text.rows` | The eight screen rows, rank 8 first |
| `text.columns` | The eight screen columns, file a first |

Both kinds use these:

| Key | Meaning |
| --- | --- |
| `text.empty` | The sign for an empty square (`.` for rows; for cells a space, which stands for any blank, a no-break space too). For rows, a line `text.empty =` with no value means a space |
| `text.pieces` | For rows, every piece sign that may appear (`PNBRQKpnbrqk`) |
| `text.king` | The signs for the kings (`K k`) |
| `text.letters.q`, `.r`, `.b`, `.n` | The signs for each piece, White's first (`Q q`) |

#### Reading a move from two boards

Only the squares that changed are used. A change is read as one move in these
cases, and is a `change` otherwise:

- One square empties and one fills. A different piece on the end square is read
  as a promotion only on the way from the row before the last to the last row.
- Two squares empty and one fills, as in en passant: the end square was empty,
  the step is one file and one rank, the mover is no king and none of the named
  pieces, and the second emptied square, on the end square's file and the start
  square's rank, held a piece of the other side. Sides are told by the case of
  letters, by the two sets of chess signs, or on a web page by color, and only
  where the board shows both.
- A king moves two files along its rank, and a second piece, not a king, comes
  from the corner on that side and lands on the square the king passed.

Whether the move is allowed is not looked at. The board that the next move is
read from is the one the engine showed after the typed move, right or wrong. An
engine must show some change after a typed move. If it prints the same board,
that is a refusal and so a fault. A first board that changes only
the two squares of the typed move, and empties the first, is taken as the typed
move alone.

A line board is read only when all of its squares have been printed. A screen
(`cells`) is read when all squares have been drawn since the last board, or else
after 5 quiet seconds or at a prompt, as it then shows. A square keeps what was
drawn on it until the screen is cleared.

An engine without `text.go` may print a single board that shows both the typed
move and its reply. The driver knows the typed move in full: it moves the rook
for castling and takes away the pawn captured en passant, and compares the
printed board with that. What is left is the engine's own change. A square that
still looks as it did before the typed move was not changed by the engine, so it
does not count where the rest makes one move, or where nothing else changed,
which is no answer. Nothing asks whether a move is allowed.
So when a printed board leaves out our move, the squares of our move are ignored:
an engine that takes our move back on purpose cannot be told apart from one that
misread it, and misreading alone is not an invalid result.

A web page that shows the typed move and its answer at once, because it answers
in the same step or draws later than the click, is read with the two typed squares.
If that does not give one move, the rook of a typed castling or the pawn taken
by a typed en passant is moved or removed where the page is seen to have done
so, and a new piece on the typed square is taken as the promotion. If the change
still cannot be told apart from the reply, the driver reports a `limit`. A page
that draws the typed move before it answers is not affected.

#### web

`web/web.mjs` opens the saved page in a headless browser and clicks squares. All
requests other than to local files are blocked. It needs Node and Playwright:
set `CHESSGOLF_PLAYWRIGHT` to the `node_modules` folder that holds it, and
`PLAYWRIGHT_BROWSERS_PATH` to the folder with its browsers. Paths in the settings
are relative to the engine's folder.

| Key | Meaning |
| --- | --- |
| `web.page.black`, `web.page.white` | The page on which the engine plays that color |
| `web.square` | A selector for a square, from the placeholders below |
| `web.click` | A selector for where a square is clicked, if that is not where it is read |
| `web.keys` | For a page that takes typed moves: the keys to press for a move, from `{from}`, `{to}` and `{promo}`, such as `{from}{to}`. No square is then clicked |
| `web.read` | For a page that shows pictures: the attribute that names what stands on a square, such as `src` or `data-p`, read in place of the text |
| `web.empty` | The values that stand for an empty square, separated by blanks, such as `0.gif`. An empty text or attribute is always empty |
| `web.white` | With `web.read`, the values of White's pieces, so the two sides are told |
| `web.message` | A selector for the text that reports the state. Each change is sent as a raw line, and the standing text is sent once in every turn of the engine. In a turn without a move, that is one second after the time for the move |
| `web.king` | What a king's square holds. Where the two sides have different signs, both, separated by a blank |
| `web.letter.q`, `.r`, `.b`, `.n` | What each piece's square holds, one or both signs |
| `web.promote.q`, `.r`, `.b`, `.n` | A selector for the button that picks the piece, clicked after the move, or for the `<option>` of a list, which is chosen before the move |
| `web.start.1`, `.2` and so on | Selectors of what a user clicks after the page has loaded and before the first move |
| `web.ready` | A selector of something that is visible when the page takes a move. It is waited for after loading and before each typed move |
| `web.settle` | Milliseconds, for a page that moves its pieces in steps: a changed board is read only after it has stood still this long |
| `web.helper` | The name of a script in `web/` that is put into the page before its own scripts, in place of a library that the saved copy lacks. It may hold no chess knowledge |

The placeholders of `web.square` and `web.click`, with `e4` as the example. `row` and `file` are counted from 0:

| Placeholder | Value | `e4` |
| --- | --- | --- |
| `{name}` | The name of the square | `e4` |
| `{0x88}` | 16 times the rank plus the file, rank 1 being 0 | `52` |
| `{index}` | 8 times the rank plus the file, rank 1 being 0 | `28` |
| `{row}`, `{file}` | The row, 0 being rank 8, and the file | `4`, `4` |
| `{nth}` | The place among the 64 squares, from 1 at a8 to 64 at h1, as CSS counts | `37` |
| `{mailbox}` | A board of 10 by 12 squares with a8 = 21 and h1 = 98 | `65` |
| `{mailbox-up}` | A board of 10 by 12 squares with a1 = 21 and h8 = 98 | `55` |

`web/jquery-stand-in.js` is such a helper: it gives the few calls of jQuery that one saved page makes to show its board.

A browser can take many seconds to start on a busy computer. The lines
`web: starting the browser` and `web: the browser started` (notes) show how far it got.

A square's content is its text and its text color, so the two colors differ; with
`web.read`, it is the attribute and the side that `web.white` gives.
The board is read in the same step as the last click or key, so that a second piece
that the page moves for a typed move is not taken for part of its answer. The
page cannot take both sides' moves. Console lines, dialogs and script errors,
also rejected promises, are sent as raw lines. A script error alone ends
nothing. A crash, or a typed move that within 2 seconds changes nothing, or only
empties the square it starts from, is a fault.
What the bridge says itself is sent as `info string note`. Other problems of the
bridge, such as a missing setting, are a `limit`.

#### Machine programs

There is no connection of their own. A program for an old machine runs in our
[emulator](emulator/README.md), which turns it into a typed program, so its
engine file uses `connection = text`.

### Building

We test exactly what we count. The engine file names the files, one to a line:

| Key | Meaning |
| --- | --- |
| `count` | A source file that counts toward the size |
| `page-text` | `<page> <number> <file>`: the source is the text of a `<pre>` block of a page; `count` names `<file>`. See [FORMATS.md](../FORMATS.md) |
| `data` | A file that is not source code, such as a table, a network, or a program whose source is not in the download. Every byte of it counts, and a compiled engine may keep it. A file named like source code is refused |
| `setting` | Text from the build or start command whose bytes are added to the size |
| `script` | `<page> <number>`: a script of a web page that counts |
| `other-script` | `<page> <number>`: a script of a web page that does not count, with the reason in a comment line above it |
| `extra` | A file the build needs that is not counted. A comment in the engine file says why |
| `keep` | A file that goes into the run folder |
| `show`, `free-setting`, `more-source`, `host`, `tool`, `read-only` | See FORMATS.md, section 3 |

For a web page, only the scripts that play chess count, so `count` refuses
`.html`, `.htm` and `.xhtml` files. `script` and
`other-script` name the script elements of the page, numbered from 1 in the order
in which a browser finds them. The content of a counted script is counted as
JavaScript, without its comments. As in a browser, a script ends at the first
`</script`, also inside a string or a comment, except after `<!--<script` within
it. A script with `src` needs no line if its file is under `count`; otherwise
`other-script` has to name it. Event handlers in the page, such as `onclick`, are
not counted unless a `setting` line names them. A person has to check that they
only pass moves on, or are named, and that no script loads or builds further code
that plays.

`build.py` takes the saved copy that the engine file names in `source`, looked up
in `sources.json`, from the folder given by `--archive`. It refuses unless the
checksums agree and `checks/<name>.md` names the same SHA-256 and holds the line
`Result: may run`. It checks the whole archive, refusing absolute paths, `..`,
links that leave the folder and device files, and drops a single top folder. A saved file is
unpacked when it is a tar archive, or a zip archive whose saved name holds a zip name, also in the middle, such as
`...__x.zip__download`.

Every option in a `build` or `run` line must be on the short list that
`build.py` has for its program (speed, warnings, names of files and of the
output, output format, version of the language, standard libraries), or be named
by a `setting` line, whose bytes count, or by a `free-setting` line with its
reason. This holds for compilers, interpreters, assemblers, the linker and the
other tools, and for the text after `sh -c` or `bash -c`. A program that
`build.py` has no list for may have no option without such a line. Code on the
command line of `gs` or `gforth` must stand in such a line as it is. Variables
that hand options to a tool, such as `GOFLAGS`, and words that the shell only
fills in when it runs need one too. Options of the engine's own program or of our
own tools, started from the build folder as `./name`, are not looked at, and
neither is what is inside a script file.

Chess code in the HTML event attributes of a page, such as `onclick`, is not part
of a script: name it with a `setting` line, so that it counts.

It then copies only the `count`, `data` and `extra` files into `<run folder>.build`, runs
each `build` line there in the sandbox, and makes the run folder with only the
`keep` files. A compiler outside `/usr` needs a `tool` line, or `--ro` and `--path`. None of the
three may exist already: the run folder, `<run folder>.build` and
`<run folder>.json`.

It also refuses:

- a name that is not a file in the download, or that is not a plain relative path;
- a program from the download, known by its first bytes, or a kept file that the
  build only copied from the download;
- a script that no line names, a number that the page does not have, a page under
  `count` that also has `script` lines, a script that does not end and a script
  inside `<svg>` or `<math>`;
- a file named both `extra` and `keep`;
- a `keep` from the download that is not in `count`, a source file in
  the run folder of a compiled engine, and a counted file that is not kept by an
  engine without `build` lines;
- a kept file that the build changed, or that is a link;
- a counted file in a language that `../tools/count.py` does not know. A data file
  that it does know, such as a network file (`.nnue`), counts with every byte and
  can be kept by a compiled engine. A data file of another name goes under
  `data`.

The record beside the run folder, `<run folder>.json`, is described in
[FORMATS.md](../FORMATS.md), section 3. It lies out of the engine's reach.
`compiler` is the first line that the command of the `compiler` line prints.
Without that line, the program of the first `build` line is asked for its
version; a shell or a file tool is not asked, and `compiler` is then empty. Sizes
are taken before the build.

### Isolation

`isolate.sh` runs builds and engines with bubblewrap: all namespaces unshared,
so there is no network; `/usr` and a few files of `/etc` read only, with the
`dist-packages` and `site-packages` folders, `/usr/games` and `/usr/local` hidden
(unless `--ro` names them); no home folder; a private `/tmp`; a cleared environment; a new session. Only the copy of
the run folder, shown as `/engine`, and `/tmp` can be written. Everything inside stops
when the program that started it dies, or at the timeout. The timeout is kept
outside the sandbox and stops the sandbox itself: a program that the system
confines (AppArmor) may refuse signals sent from inside.

| Limit | Run | Build |
| --- | --- | --- |
| Address space per process (`memory`) | 1024 MB | 4096 MB |
| Processes and threads (`processes`) | 64 | 128 |
| Largest file written | 256 MB | 256 MB |
| `/tmp` | 256 MB | 256 MB |
| Core dumps | off | off |
| Time | 3600 s | 600 s |

The memory limit counts reserved address space, not memory in use. Java, Node and
browsers reserve far more than they use, so they need a large value, or 0 for no
limit. The web connection uses 0 and 512 processes, which leaves its memory use
unbounded. A program that runs out of memory looks like a crash, so run it
again with `--memory 0` or a larger number before you judge it. Threads reserve address space too, about 8 MB each. There is no limit
on the total size of files written to the copy of the run folder.

### Tests

    cargo test
    CHESSGOLF_PLAYWRIGHT=... PLAYWRIGHT_BROWSERS_PATH=... cargo test -- --include-ignored

The tests use small stand-ins that know no chess. They need Linux with
bubblewrap, prlimit and Python 3. The web tests also need Node and Playwright.
