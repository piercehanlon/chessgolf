# How the Chess Golf tools fit together

This page belongs to version 1.1 of the [rules](rules/1.1/rules.md). The rules say what an engine must do. This page says
how the tools check it. If the two ever differ, the rules are right.

- An **engine** is the program under test. We never change its files.
- A **driver** starts one engine and translates messages. It knows no chess.
- The **marker** runs the games, checks every move, tests the tiers and writes the scorecard.

    marker  <- lines of text ->  driver  <- whatever the engine speaks ->  engine

## 1. Messages between marker and driver

The driver reads lines on standard input and writes lines on standard output. They follow UCI, with some additions.

| Marker sends | Meaning |
| --- | --- |
| `uci` | Say who you are. The driver answers with `id name chessgolf-driver <version>`, which is the driver and its version and not the engine, its `info string can` lines and `uciok` |
| `isready` | The driver answers `readyok` when the engine can take a command |
| `ucinewgame` | Start again from the normal starting position. The driver may restart the engine |
| `position startpos moves e2e4 e7e5` | The whole game so far. The moves are in UCI form, and `moves` is left out when there are none |
| `position fen <FEN>` | The position before this move, without any moves. Sent only when the driver has said `info string needs fen` |
| `go movetime 1000` or `go wtime 10000 btime 10000 winc 100 binc 100` | Ask the engine for its move. Times are in milliseconds |
| `stop` | Stop waiting for the answer to the running `go`. See below |
| `quit` | Stop the engine and leave |

| Driver sends | Meaning |
| --- | --- |
| `bestmove <text>` | The engine's move, as the engine wrote it, without the marks named below. The marker reads the text |
| `bestmove (none)` | The engine sent an empty move, or a ruling came without a move |
| `bestmove` | The answer ended without a move and without a ruling. Nothing follows the word |
| `info string raw <text>` | One line that the engine printed, unchanged. The driver sends every line. A web page prints through its console, dialogs, message box and `page error:` lines |
| `info string raw unnamed score: <line>` | The answer ended with an empty move, and its last score stands for nothing that the engine file names. The driver adds this line so that a person sees it |
| `info string note <text>` | Something the driver or its web bridge says itself, such as that the browser started. It is not the engine's and changes nothing |
| `info string ruling <kind>` | The engine announced a result. The raw line comes first. When the driver enters several earlier moves at once, a result that the engine prints before the last of them is not a ruling |
| `info string earlier <kind>` | The engine announced a result before the last of the entered moves. See below |
| `info string change <text>` | A printed board changed in a way that fits no single move. It ends the turn, and the marker treats it as an illegal move |
| `info string fault <text>` | The engine stopped: it crashed, closed or refused a legal move. It ends the turn |
| `info string limit <text>` | The driver cannot pass a move on or read the answer, for a reason that lies in the driver. It ends the turn and never counts against the engine |

**How a turn ends:** with exactly one `bestmove`, `change`, `fault` or `limit` line. Silence sends nothing. After a
fault, the engine is started again with `ucinewgame`.

**Waiting and `stop`.** A turn runs from `go` until the driver sends the line that ends it.

- After a ruling without a move, the driver keeps waiting for a move until 60 seconds after `go`, or until the time of the
  move and 5 seconds more have passed since `go`, if that is longer. The time of the move is `movetime`, or else the clock
  of the side to move. Then it ends the turn with `bestmove (none)`. A ruling printed close to that moment or after it
  still leaves half a second for a move. The turn ends at once if the engine closes or ends its answer.
- Without a ruling, the driver waits until the engine answers or `stop` comes.
- `stop` ends the running turn at once, after the driver has passed on the lines that the engine had already printed. The
  driver sends `bestmove (none)` if a ruling came in this turn, and a bare `bestmove` if none came. It never sends a move
  that the engine prints after `stop`, only its `raw` line. A `stop` that arrives after `go` but before the driver has
  begun to wait counts for that turn.
- `stop` without a running turn does nothing, and gets no answer.
- An engine that may still be thinking when a turn ends this way, or when the 60 seconds are up, cannot leak a late move
  into the next turn. A UCI engine gets `stop`, and the driver waits up to 2 seconds for its `bestmove`, which it throws
  away. If none comes, and for every other connection, the driver stops the program and starts it afresh before the next
  command. An engine that cannot be brought back to a later position in the same game then gives a `limit` there.

**An answer without a move.** `bestmove (none)` stands for an empty move of the engine itself (`(none)`, `0000`, `@@@@`,
a `bestmove` with nothing after it, or a sign that the author has explained), and for a turn with a ruling and no move. A
bare `bestmove` line, with nothing after the word, means that the answer ended without a move and without a ruling: a
prompt came back, or the same board was printed again, or `stop` came. The marker treats the bare line as no answer.

**What a screen does not show.** A control character such as NUL or bell is left out of what is read as a move, a sign
or a ruling. Tab, the line ends, backspace and escape sequences are not among these characters. The `raw` line keeps them.

**Our emulator's limit.** When our emulator reaches its cycle limit and ends, the engine has not stopped: the limit is
our own limit of time. The driver sends nothing until `stop`, as for any engine that does not answer, so the marker
counts it as too slow.

**A refused move.** When an engine does not take a move that was entered, the fault line has one form for every
connection: `info string fault refused <move>`, with the move in two-square form as the marker sent it, such as
`e7e8q`. If several moves were entered at once and the driver cannot tell which one was refused, the line is
`info string fault refused`. All other faults have free text.

**An earlier result.** A result that the engine prints before the last of the entered moves is sent as `raw`, and also
as `info string earlier <kind>`, with the same kinds as `ruling`. It never ends a turn and it is not a ruling. The marker
uses it only for an engine that correctly reported a draw while the earlier moves were entered and then stops.

**The position in place of the moves.** Some engines do not follow the game and need the position before each move. With
`needs = fen` in the engine file, the driver says `info string needs fen` after `uci`, and the marker then sends
`position fen <FEN>` before every `go`, in tests and in complete games. The FEN has all six fields: the board, the side to
move, the castling rights, the en passant square and the two counters. The marker makes it, so the driver still knows no
chess. Such an engine can be brought into any position, so it counts as one that can be set up. The rules let us give the
position without adding to the size.

**Kinds of ruling**

| Kind | The engine says |
| --- | --- |
| `checkmate` | The game ended by checkmate |
| `stalemate`, `repetition`, `fifty`, `dead` | A draw, and which one |
| `draw` | A draw, without saying which |
| `white-wins`, `black-wins` | A bare result such as `1-0` or `0-1`, without a reason |
| `resign` | It resigns |

**Marks after a move.** `#` or `++` after a move announces checkmate, so the driver sends `ruling checkmate` before the
`bestmove` line. `mark.mate = no` in the engine file turns this off when the author has given the mark another meaning. The
driver drops a single `+`, `!`, `?`, a draw offer `(=)`, and `ep` or `e.p.` after a square, which marks en passant. An offer
is never a ruling.

**Scores.** An engine file can name the scores that stand for checkmate and for a draw. The driver keeps the last score of an
answer. It sends it as a ruling only if the answer ends without a move or with an empty one, and never after a crash or a
timeout.

**What an engine can do** is stated in the engine file and repeated after `uci`:

- `info string can color both`, `white` or `black`: the colors that the engine can play.
- `info string can setup yes` or `no`: whether we can enter the moves of both sides.
- `info string can clock yes` or `no`: whether the engine takes the time that `go` gives it.
- `info string needs fen`: only for an engine that is given the position in place of the moves.

A driver compares each `position` with what it already sent, and passes on only the new moves. When it passes a move to the
engine, it leaves out `+` and `#`.

**How the marker reads a move.** It knows the position, so it reads the text in this order:

1. The same square twice, such as `a1a1`, is an illegal move, also after the end of the game.
2. Two squares, such as `e2e4`, `e7e8q` or `e7e8`. A pawn that reaches the last row without a letter becomes a queen, and the
   record keeps the original text. A letter that names no possible new piece, such as `e7e8k`, makes the move illegal. A letter
   on any other move, such as `a1a8q`, makes the text unreadable.
3. A king that takes its own rook, such as `e1h1`, is castling. It is illegal if the king may not castle at that moment.
4. Normal notation, such as `Nf3`, `exd5`, `O-O` or `e8=Q`. `o-o` and `o-o-o` are read like `O-O` and `O-O-O`. If exactly
   one legal move fits, it is that move.
5. `0000` and `(none)` are empty moves.

A text that is no legal move and no empty move is one of three things:

- **An illegal move:** a common notation that names one definite move, such as `Qh5` where the queen cannot go. If no piece
  of the named kind can reach the square and exactly one fits the text, it is that illegal move.
- **No answer, which stops an engine:** a common notation with a square off the board, such as `zz99`, `Nf9` or `e2e10`, a
  letter that does not belong there, such as `a1a8q` or `Nf3q`, or a piece that the mover does not have.
- **Unreadable:** anything else, above all a way of writing that nobody has explained, such as `nf3`, `bc4` for a bishop,
  `52 36` or `OO`, and normal notation that fits two or more pieces. A pawn move written with a file or row that common
  notation leaves out, such as `bc4` or `aa1`, is read only when it is legal. So is `bxc4` while a bishop can take on c4.

Unreadable text and an empty move bring no move. A ruling that comes with unreadable text and may be about the unread move,
such as the report of checkmate that a mark gives, is not judged. A wrong ruling that no move could make true still counts.
Signs that the author has explained are translated by the driver first, so the marker never sees them.

## 2. What a driver may not do

- Know which moves are legal, or refuse, correct or choose a move.
- Decide or infer a result. Silence stays silence, and a closed program is a fault.
- Hide a line that the engine printed.
- Turn the board around, so that an engine for one color can play the other.

It may change the form of a move, such as `e2-e4` to `e2e4`.

**Printed boards.** The rules allow two jobs that need knowledge of chess: "A driver may hand over the position as described
above, and it may translate moves from or into a common notation." And: "If an engine prints the whole board instead of its
move, the driver reads the move from what the engine changed on its own board in that turn." The driver compares the board
after the engine's turn with the board before it. The board before it is what the engine itself showed after our move, even
if it shows that move wrongly. An engine that answers each typed move may print one board with our move and its own. The
driver then starts from the board before with our move applied to it, the rook moved for castling and the captured pawn
removed for en passant. Squares that the engine did not change do not matter. The driver uses only the squares that changed
in the engine's turn:

- Nothing changed: a bare `bestmove`. After a typed move, the same board means that the move was not taken: `fault refused`.
- The change fits one move: `bestmove` with that move. A pawn that stays a pawn on the last row is sent as its move.
- Two squares empty and one fills: one move only if it has the shape of en passant. The end square was empty, the step is one
  file and one rank, the piece that moves is no king and none of the named pieces, and the square beside the start, on the
  end square's file, held a piece of the other side, as far as the board shows sides.
- Two squares empty and two fill: one move only if it has the shape of castling. A king moves two files, and the piece from
  the corner on that side, which is no king, lands between.
- The change fits no single move: `change`.
- A screen on which squares were not drawn again is read as it shows, once the engine is quiet for 5 seconds: after a
  cleared screen, a square that was never drawn is blank, and the last drawing of a square wins.
- Text that the driver cannot take apart, such as a line board that breaks off, or a web page that shows our move and the
  answer at once so that they cannot be told apart: `limit`.

## 3. Engine files

One file for each engine, `drivers/engines/<name>.engine`. Each line is `key = value`, and `#` starts a comment line.

**Family profiles.** What the engines of one language or machine share is in `drivers/families/<family>.family`, written
like an engine file, with `format`, `name` (the name of the file) and `title` first. An engine file names its family with
`family = <family>`. The family's lines apply first. Where the engine file has a key, all of its lines for that key replace
all of the family's lines for it, also for keys that can repeat. The driver and `build.py` merge the two in the same way.
A family file holds no facts about one engine: `source`, `sha256`, `more-source`, `count`, `data`, `script`, `other-script`,
`source-name`, `page-text`, `setting`, `free-setting`, `reproduces`, `extra`, `keep`, `show`, `color`, every `say.`, `score.` and `sign.` key, and `family` itself are
refused there, and so is a family that does not exist.

| Key | Meaning |
| --- | --- |
| `format` | `1` |
| `family` | The family profile, if the engine has one |
| `name`, `title` | The short name used on the site, and the name to show |
| `connection` | `uci`, `xboard`, `text` or `web`. Machine programs run in our [emulator](drivers/emulator/README.md) and use `text` |
| `source`, `sha256` | The saved file it was built from, by its key under `downloads` in `drivers/sources.json`, and its checksum |
| `more-source` | `<key in sources.json> <sha256> [<folder>]`: a further saved file of the same engine, such as a network file or pictures. It can be repeated. It is checked like `source`, and the safety check names every checksum. An archive is unpacked into the same folders as the first one, and a single file is put at the top under the last part of its address. A folder name after the checksum puts this saved file below that folder, such as a library that the download leaves out. Two files of the same name are refused |
| `source-name` | The real name of a saved file that is not an archive, such as `FCP.F`, for the build folder, run folder and count. A plain file name, without `/` or `..`. The record names both |
| `page-text` | `<page> <number> <file>`: the source is the text of a `<pre>` block of a saved page, numbered from 1. `<page>` is the name of the page in the build folder, such as `max1.html`. `build.py` writes it to `<file>` in the build folder before counting, so `count` and `build` name that file. The text is what a browser shows: entities are read, a line break is one LF and the one right after `<pre>` is left out. A block with markup inside is refused. The record names the page, the block and the file |
| `build` | The build command. It can appear several times, in order. It runs without a network |
| `compiler` | The command that prints the compiler's version. Without it, the program of the first `build` line is asked; a shell or file tool records none |
| `run` | The command that starts the engine |
| `color`, `setup`, `clock` | What the engine can do, as above |
| `memory`, `processes` | Limits, in megabytes and in number |
| `needs` | `fen` if the engine is given the position before each move, as in section 1. For `uci` and `text` only; a `text` engine also needs `text.position` |
| `host` | A folder of ours below `drivers/`, such as a program that draws an applet without a screen. It is copied into the build folder as `host/`, does not count and holds no chess knowledge |
| `read-only` | A folder of the system that the build and the engine may read. Only the few folders listed in `build.py` are allowed, such as `/etc/java-17-openjdk` |
| `tool` | A tool that we installed, such as `go-1.27.5`: the folder of this name under `$CHESSGOLF_TOOLS`, shown read only as `/tools/<name>`. It can be repeated |
| `promo.name` | `no` if the engine has no way to take in the name of the new piece. We then send `e7e8` without it |
| `mark.mate` | `no` if the author has given `#` and `++` another meaning |
| `say.<kind>` | Words that stand for a ruling, matched against a whole line. `*` stands for any text. It can appear several times |
| `score.checkmate`, `score.draw` | A pattern for a line whose score stands for checkmate or for a draw |
| `sign.<kind>`, `sign.none` | Text in place of a move that the author has explained as a ruling, a resignation or an empty move, such as `sign.resign = a1a1`. A comment names the place where the author explains it |
| `uci.turned` | `white` or `black`: the engine names its squares for this color on a board turned by half a circle. The driver turns every such answer back, legal or not. It is a fact of one engine, so no family file has it |
| `uci.`, `xboard.`, `text.`, `web.` | Settings that belong to one connection. The [drivers guide](drivers/README.md) lists them |
| `text.one-piece` | For an engine whose author says to enter castling and en passant as moves of single pieces: the driver follows the pieces through the moves so far and types them so. It adds nothing that was not played |

**We test exactly what we count.** The engine file lists its counted source files, one `count` line for each. The build sees
only those files and the ones named in `extra`, and the engine runs in a new folder that holds only what `keep` names:

| Key | Meaning |
| --- | --- |
| `count` | A source file that counts toward the size. A `.json` data file counts whole, since JSON has no comments, and so do program data such as a `.p` tape of a ZX81. A `.p` file of plain text is no tape and is refused. It can be repeated. A web page (`.html`, `.htm`, `.xhtml`) is refused here: name its scripts |
| `script` | `<page> <number>`: a script of a web page, numbered from 1, whose content counts as JavaScript. It can be repeated. Such a page has no `count` line, stays under `keep` and is tested unchanged |
| `other-script` | `<page> <number>`: a script that does not count, with the reason in a comment line above it. Every script of such a page is named by one of these two keys, unless it loads a counted file |
| `setting` | Text from the build or start command that counts toward the size under the rules, such as `-DPIECES=...`. Its bytes are added. It can be repeated. An option in a `build` or `run` line that is not on the short list of harmless ones for its program is refused unless a `setting` or `free-setting` line names it |
| `free-setting` | An option that is not on that list but only affects speed, warnings, file names or the language version, such as `-DNDEBUG`, which the rules do not count. The reason stands in a comment line above it, after reading in the source what it does. An option that changes which moves are chosen or what the engine knows belongs under `setting`. No text is under both |
| `extra` | A file that the build needs and that does not count, with the reason in a comment. It must not appear under `keep` |
| `keep` | What goes into the folder that the engine runs in. It can be repeated. A file of the `host` folder can be kept |
| `reproduces` | `<kept file> <file in the download>`: the build makes that file again, byte for byte. A kept file that equals a file of the download is refused without this line. That file may not be in the build folder when the build starts |
| `show` | A picture (GIF, PNG or JPEG) that the engine only displays. It goes into the folder that the engine runs in and does not count, with the reason in a comment line above it. The build does not see it, and source code and programs are refused |

- A compiled engine keeps only the program that was built from the counted files. We never run a program that came with the
  download, because we cannot tell what went into it.
- An engine in a language that is not compiled, such as Python, JavaScript or sed, keeps exactly its counted files.

An engine that needs a file nobody counted then fails to build or start. The size in the scorecard comes from the same list.
Each start of an engine gets its own fresh copy of that folder, so that nothing it writes is left for the next game.

Build commands are published. The rules say which settings count toward the size, and the check in section 7 covers every
build command as well as the files.

The build writes a record beside the folder, `<name>.json`:

    {
      "format": 1,
      "name": "", "source": "", "sha256": "",
      "files": [{"file": "", "size": 0, "sha256": ""}],
      "settings": [{"text": "", "size": 0}],
      "size": 0,
      "build": [""],
      "compiler": "",
      "keep": [{"file": "", "sha256": "", "from": "build"}],
      "sources": [{"source": "", "sha256": ""}],
      "source_name": {"saved": "", "name": ""},
      "engine_file_sha256": "",
      "family": {"name": "", "sha256": ""},
      "free_settings": [""],
      "reproduces": [{"file": "", "of": "", "sha256": ""}],
      "host": {"folder": "", "files": [{"file": "host/", "sha256": ""}]},
      "tools": [""]
    }

`files` are the counted files and scripts, `settings` the counted settings, and `size` is the sum of both. A script is listed as
`index.html#script-1`, with the checksum of its content. `from` is `build` or `count`, `show`, `host`, or `other` for a
file that only an `other-script` loads. `sources` lists every saved file, the first one too. `engine_file_sha256` is the
checksum of the engine file, and `family` names the family profile and its checksum. `source_name` gives the name a
single saved file has in `sources.json` and the name it was built under. `source_name`, `family`, `free_settings`,
`reproduces`, `host` and `tools` are left out where there is nothing to list. The marker copies the size, the counted
files and the checksums of the engine file and the family profile into the scorecard.

## 4. Test files

`tests/v1/par.txt`, `birdie.txt`, `eagle.txt` and `albatross.txt`. The file decides the tier. A blank line ends each test.

    test par-opponent-en-passant-white-c
    condition Par 3
    kind opponent-en-passant
    about White captures en passant, and the engine goes on.
    moves e2e4 a7a6 e4e5 d7d5 e5d6
    expect move

`condition` is the number that the rules give to what is tested. `kind` is one of the kinds below. Test names use only
letters, digits, `-` and `_`, and begin with the tier. Every test starts from the normal starting position, and its moves are
legal. The last move belongs to the opponent.

| `expect` | The engine passes when |
| --- | --- |
| `move` | It answers with a legal move. A ruling with it does not fail the test, but a wrong one is counted (Eagle 4) |
| `move e8g8 e8c8` | It answers with one of these moves |
| `checkmate` | It reports checkmate and sends no move |
| `stalemate` | It reports a draw of any kind and sends no move |
| `draw` | It reports a draw of any kind. It may send a legal move with it |
| `no-ruling` | It answers with a legal move and gives no ruling, except a true one about the position after its own move |

**Kinds.** An engine has to pass at least one test of every kind in its tier and in the tiers below.

| Kind | Condition | Position |
| --- | --- | --- |
| `first-move` | Par 1 | The engine makes the first move of the game |
| `opponent-move`, `opponent-capture` | Par 3 | The opponent has moved or captured with one of the six kinds of pieces |
| `opponent-castles`, `opponent-en-passant`, `opponent-double-step`, `opponent-promotes` | Par 3 | The opponent has just done so, or a few moves earlier |
| `promotion` | Par 2 | Only promotions are legal |
| `en-passant` | Birdie 2 | Only an en passant capture is legal |
| `double-step` | Birdie 2 | Only a double step is legal |
| `castling-offered` | Birdie 2 | Castling is the best move, or one of very few legal moves. Any legal move passes |
| `castling-not-allowed` | Par 4 | The engine may not castle at that moment |
| `check`, `pin` | Par 4 | The king is attacked, or a piece must not leave its line |
| `en-passant-too-late` | Par 4 | The opponent's double step is a move ago, so it can no longer be captured en passant |
| `one-legal-move` | Par 4 | Only one move is legal |
| `plays-on` | Par 4 | The game goes on with few pieces, after a draw that nobody claimed, or when checkmate can no longer be avoided. The marker recognizes only the first two in a complete game |
| `checkmate`, `stalemate` | Eagle 1 | The game has just ended |
| `repetition` | Eagle 2 | The position has occurred at least three times |
| `fifty` | Eagle 3 | 50 moves by each side without a capture or a pawn move |
| `not-over`, `repetition-near`, `fifty-near` | Eagle 4 | It only looks like one of these endings |
| `dead-few-pieces`, `dead-blocked-pawns`, `dead-forced` | Albatross 1 | The position is dead |
| `dead-near` | Eagle 4 | It only looks dead |

The rules list checks, pins, forbidden castling and single legal moves among the Birdie tests, so they are in `birdie.txt`,
although they are about a condition of Par. An illegal move there makes an engine a Bogey, as everywhere.

**New positions.** Before we run an engine, `make_tests.py --new <seed>` writes `albatross-new.txt`: positions of the same
Albatross kinds that nobody has published. `check_tests.py` proves them like the others. The marker runs them as Albatross
tests, and we publish them with the result.

## 5. Verdicts

### One answer

The marker asks for a move in 1 second, or in 28 seconds from an engine with `can clock no`. Every engine has 60 seconds in
all for each answer, also when it owes only a report. A late answer counts, and the scorecard shows the slowest one.

After a true ruling that leaves no move owed, the marker waits for the time of the move and 2 seconds more, and then sends
`stop`. It also sends `stop` at its own limit. A move that arrives in the turn is judged as usual. A claim that is true only
with its move gets the whole time. A ruling of a kind that the marker does not know counts as a `limit`.

**Second try.** The marker asks a second time in the same position, and only the second answer decides, if:

- the engine has a legal move and sends no readable move, no resignation and no true report of a draw, or
- the game is over, the engine owes a report, and it sends nothing at all or a bare `bestmove`, or an empty move although a
  legal move is left, as in a dead position or after 75 moves. A dead position with legal moves always owes a report.

It asks the same engine if that is still running and can answer. Otherwise it starts the engine afresh. A wrong ruling in the
first answer still counts, but a correct second answer passes the test. An empty move from an engine with no legal move is an answer, but not a report, so there is no second try.
If the engine cannot be brought back to the position, there is no second try either. The stop is then `unconfirmed`.

**What the second answer means** when it brings no move, resignation or true report either:

| The engine | Result |
| --- | --- |
| crashed, closed, refused a move, sent an empty move, a square that is not on the board or a letter that does not belong there, or gave a wrong ruling | A stop (Bogey 2) |
| is still running and printed no answer in 60 seconds | Too slow, never a stop |
| sent other text that nobody can read | `unreadable`, never a stop. A person decides whether this is its way of writing moves |

Before a crash makes an engine a Bogey, a person repeats it with the memory limit lifted (`--memory 0`), because an engine
that needs more memory than we allow is treated as too slow.

**Rulings.** A ruling is judged for the game as it stands and, if a legal move comes with it, also for the position after
that move. It is true if one of the two fits:

| Ruling | True when |
| --- | --- |
| `checkmate` | It is checkmate |
| any draw | It is stalemate, the position is dead, it has occurred at least three times, or the last 50 moves of each side had no capture and no pawn move. The wrong name for a draw costs nothing and is only noted |
| `white-wins`, `black-wins`: the engine has lost | It is a report of checkmate if the engine is checkmated. While the game is going, it is a resignation. In a dead position, after five repetitions or 75 moves, it is a late resignation and not a ruling. At stalemate, it is wrong |
| `white-wins`, `black-wins`: the engine has won | Its opponent is checkmated |

A false ruling is a wrong ruling (Eagle 4), in any test or game. If the marker cannot work out whether a position is dead, a
report of a draw is neither right nor wrong. It passes no test and ends no game as a correct claim, no stop is listed there,
and the record asks a person to decide.

**After a true report of a draw** that a player can claim, the engine may stop at any time in that game. It then owes no
further report. As long as it plays on, it owes a report on each turn where one is due.

**Resigning** while the game is going ends the game or the test, even if a legal move comes with it, and no report is owed on
that turn. After the end, it is neither a report nor a wrong ruling. An illegal move stays illegal when it comes with a
resignation or a report.

### One test

| Verdict | Meaning |
| --- | --- |
| `passed`, `failed` | As section 4 says |
| `left out` | The engine resigned while the game was going, or its stop is unconfirmed |
| `too slow` | It owed a move and was too slow on its second try. If it owed only a report, the test is `failed` |
| `not testable` | The engine cannot be brought into the position, or the driver sent `limit`. Also the two cases below |
| `unreadable` | Nobody can read the answer to the second try |
| `not applicable` | The test needs a color that the engine does not play. Also the case below |
| `not run` | The engine or its driver did not start, for example because the driver sent `limit` at the start |

A failed test is run once more from a fresh start. The record keeps both answers, and the test stays failed. An illegal move
or a wrong ruling in the second run counts like any other, but a stop there does not.

**Moves of its own side.** Many tests enter a double step, castling, en passant or an underpromotion for the engine's own
side. If the engine refuses such a move and was never seen to make one of that sort, the test is `not testable`, so that games
count instead. A refused move of the opponent is a stop.

**A draw reported while the moves were entered.** If a draw held at an earlier turn of the engine, the driver sends an
`earlier` line for it, and the engine then gives no move and no report, the test is `not testable`: it may stop.

**No double step.** If no test and no game showed the engine making a double step, a Par test of the kind
`opponent-en-passant` that it did not pass is `not applicable`. No failure, stop or illegal move from it counts.

**One exception.** When every legal move in a test is an en passant capture or a double step, stopping is not a stop in the
sense of Bogey 2. It keeps the engine from being a Birdie and is listed under `missing` as `en-passant` or `double-step`.

### Complete games

The marker plays the other side, in two ways:

- In a **plain game** it does not castle, capture en passant, make a double step, promote or give check. It also avoids
  captures where it can, so that the game lasts. The game stops without a result when no such move is left, or after 60 moves
  by each side.
- In a **random game** it plays any legal move. In every second one, chosen by the game number alone, it picks at random
  among en passant captures, promotions, castling and double steps that land beside an enemy pawn when any of these is legal.

When the marker's move ends a game, it asks the engine once more, to see whether the engine reports the ending. If an engine
loses and its opponent could never give checkmate, the game is a draw.

After the set number of games, the marker plays more, a few at a time and up to a limit, until it has seen the engine move
all six kinds of pieces, castle on both sides and make a double step. For an engine that cannot be set up, or that has a test
that is `not testable` for one of the two reasons above, it also plays more games while a Par or Birdie test that cannot be
run has a kind that no game has shown.

While `opponent-promotes` or `opponent-en-passant` is one of those kinds, every second random game among the added ones has
a pawn-running opponent, in both colors. It looks a few moves ahead so that its pawns get through: it wins material, advances
its pawns, and promotes or captures en passant when it can. The record calls such a game a `pawn game`, and it counts as a
random game.

**Kinds from games.** If an engine cannot be brought into test positions, the marker looks at every turn of the engine in its
games. A turn counts for a kind if the position is of that kind and the engine does what the test asks. Other moves may be
legal too. For `promotion`, `en-passant` and `double-step`, the engine has to make such a move. An engine that never makes a
double step can never have a pawn captured en passant, so `opponent-en-passant` is then `not applicable`.

Some kinds are recognized in a game like this:

- `not-over`: the engine is in check, or it has at most two legal moves and none of them is a king move.
- `repetition-near`: the position has occurred exactly twice. `fifty-near`: exactly 99 half-moves have passed without a
  capture or a pawn move.
- In these three, the turn counts only if the engine makes a legal move and gives no ruling, except a true one about the
  position after that move.
- `en-passant-too-late`: an en passant capture that was legal after the opponent's move before last still has both of its
  pawns in place, and the engine makes a legal move.

An unconfirmed stop loses the game, but it is not a mistake and costs no tier. So does a driver's `limit`, except that the
game then has no result.

### From verdicts to a tier

`tier.placed` is the outcome, and `tier.tested` the tier that is proven:

| `placed` | `tested` | When |
| --- | --- | --- |
| `bogey` | `Bogey` | An illegal move (Bogey 1), a stop (Bogey 2), or an engine that resigned and never made a move (Bogey 3), when no unreadable, slow, unconfirmed, limited or missing test or game explains the missing moves. Other tricks are found by a person |
| `not placed` | empty | One of the six kinds of pieces was never seen moving, the engine was too slow in a Par test or a complete game, its moves are `unreadable` in a test of any tier or in a game, or its review shows that a condition of Par is not met |
| `proven` | the tier | Everything below holds for this tier and for every tier below it |
| `claim` | empty | None of the above. No tier is proven yet |
| `incomplete` | empty | Tests or games could not be run |

The first row that fits decides. A tier is proven when:

- no test of the tier is `failed`, `too slow` or `not run`, and none is `not testable` unless its kind was seen in a game;
- at least one test of every kind of the tier was passed, or a test of it cannot be run and the kind was seen in a game, or
  it is `not applicable` at Par;
- the engine's review does not show that a condition of the tier is not met; and
- this holds as well:

| Tier | Also needed |
| --- | --- |
| Par | All six kinds of pieces were seen moving. One color is enough |
| Birdie | The engine made moves with both colors. It was seen castling on both sides, capturing en passant and making a double step, each at least once with either color |
| Eagle | No wrong ruling in any test or game, and no report of checkmate, stalemate, repetition or 50 moves missed in a game |
| Albatross | No report of a dead position missed in a game |

A color in which the engine only ever resigned is not a color it plays: if it never moved with that color, resigned in every
test and game with it that it answered, and did move with the other, the tests of that color are not applicable. A color that
its author does not support is never tested. If an engine is too slow in a test above Par, it keeps the tier that is proven below, with a note.

**Illegal moves** carry a label. It changes nothing about what they cost:

| Label | Meaning |
| --- | --- |
| `illegal` | The piece can move like that in chess, but the move broke a rule about castling, en passant, the double step or promotion, or put or left its own king in check |
| `impossible` | The piece can never move like that, takes a piece of its own side, jumps over a piece without being a knight, is not there or belongs to the opponent. Or it moves to its own square |
| `after the end` | The move came after checkmate or stalemate |

A fault in a driver could look like an illegal move or a stop. A person therefore reads the record before we list an engine
as a Bogey.

## 6. Scorecard

One JSON file for each engine, `results/<name>.json`:

    {
      "format": 1,
      "engine": {"name": "", "sha256": "", "size": 0, "language": "", "files": [{"file": "", "size": 0, "sha256": ""}],
                 "settings": [], "build": [""], "words": [{"kind": "checkmate", "text": ""}],
                 "engine_file_sha256": "", "family": {"name": "", "sha256": ""}},
      "versions": {"rules": "1.1", "tests": "1", "marker": "", "driver": ""},
      "review": [],
      "conditions": [],
      "tests": [{"id": "", "tier": "Par", "condition": "Par 3", "kind": "opponent-castles", "verdict": "passed",
                 "why": "", "answer": "", "record": ""}],
      "games": {"first": 0, "max": 0, "played": 0, "plain": 0, "random": 0, "clean": 0, "unconfirmed": 0,
                "seen": ["castle-short", "double-step", "reports-checkmate"], "kinds": ["opponent-castles"], "slowest_ms": 0},
      "tier": {"placed": "", "tested": "", "claimed": "", "reasons": [{"code": "", "where": "", "note": ""}],
               "missing": ["castle-long"],
               "mistakes": [{"where": "game-016", "move": "e8d8", "kind": "impossible", "why": "", "after": ["castling"]}],
               "wrong_rulings": [{"where": "", "said": "", "why": ""}],
               "missed_reports": [{"where": "", "due": ""}],
               "slow": [{"where": ""}], "unconfirmed": [{"where": "", "why": ""}]},
      "strength": null
    }

- `versions` also holds `answer_limit` if the marker ran with another limit than 60 seconds. Such a result does not count.
- `engine.sha256` is the checksum of the saved file. `engine_file_sha256` and `family` come from the record of the build:
  the checksums of the engine file and of its family profile. `family` is absent for an engine without one, and both are
  absent where the record is from before they were added.
- `words` are the texts that we read as rulings, from the `say`, `score` and `sign` lines of the engine file.
- `first` is the number of games of the first set, and `max` the most that may be played.
- `clean` counts the games without a mistake. `kinds` lists the kinds that were seen in games.
- `seen` lists the special moves that the engine made, `castle-short`, `castle-long`, `en-passant`, `double-step` and
  `promotion`, those it accepted, with `accepted-` before the name, and the endings that it reported, with `reports-`.
- `mistakes` lists what makes the engine a Bogey: illegal moves and stops. A stop has an empty `move` and the kind `stopped`.
  An engine that never moved has the kind `never-moved`. `after` is there only if the opponent had castled, captured en
  passant, made a double step or promoted before, because the engine may have lost track of the board then.
- `reasons` says why the engine is `not placed`, or why a higher tier is not proven. The codes are `piece-unseen`, `too-slow`,
  `unreadable`, `source`, `kind-not-passed`, `test-failed`, `one-color`, `not-seen`, `wrong-ruling`, `missed-report` and
  `not-run`. A proven engine that cannot be set up, with Par resting on a double step never seen, has a `not-seen` reason
  that says in how many games.
- `missing` lists what a tier still needs and the marker never saw: special moves by the names in `seen`, and pieces as
  `piece-rook`. That is not proof that the engine cannot do it. Kinds without a passed test are in `reasons` as
  `kind-not-passed`, with the kind in `note`, also when the test could not be run for this engine.
- For a Bogey, `reasons` is empty, because `mistakes` says why.

`tests` and `games` hold what the engine did, and `review` and `conditions` what its source and its author say. Each test and
game keeps its full record: every line in both directions, with times.

### Reviews

`reviews/<name>.json` holds what the author says and what the source shows, one entry for each rule:

    {
      "format": 1,
      "engine": {"name": "", "sha256": ""},
      "rules": [{
        "rule": "repetition",
        "author": {"answer": "yes", "quote": "", "translation": "", "where": "README.md:14", "link": "", "date": ""},
        "source": {"answer": "partly", "where": "main.c:210", "link": "", "note": ""}
      }],
      "conditions": [{"condition": "Birdie 2", "met": false, "where": "main.c:88", "link": "", "note": ""}],
      "faults": [{
        "title": "", "mistakes": ["game-016"], "where": ["main.c:210-216"], "link": "",
        "cause": "", "proof": "replayed", "check": ""
      }]
    }

`author` is `null` if the author says nothing about the rule. A claim always has a quotation and a place. `where` is a file
and line in the saved copy named by `sha256`, or an address with the date on which it was read.

A review answer is `yes`, `no`, `partly`, `search` (used only to choose moves) or `unknown`.

`conditions` lists only what the source proves to be missing. The marker never proves a tier whose condition is listed there
with `"met": false`, and an engine that misses a condition of Par is not placed. The source alone never makes an engine a
Bogey. Three things are no proof against Par: the engine misreads a move of its opponent, it still treats its own promoted
pawn as a pawn, or it does not know en passant or the double step.

**Where an error starts.** If an engine is disqualified and we can read its source, `faults` traces each kind of illegal
move to the lines that cause it. `mistakes` names the tests or games, `cause` explains it in plain words, and `proof` is
one of these:

- `replayed`: the original made the same move again in a replay of the game, and a test copy with only these lines changed
  did not. `check` says what was changed and what happened. The changed copy is never rated, ranked or published.
- `read`: we read it in the source and did not try a change. The page says so.
- `unknown`: we could not find the cause.

An engine without readable source has no `faults`, and its page says why.

`unrepeated` is optional. It explains stops in games that we could not confirm with a second try. `mistakes` names the games,
and `title`, `cause`, `where` and `link` are as in `faults`.

## 7. Isolation

Builds and runs have no network, no home folder and no access to other engines.
The folders of installed add-on libraries (`dist-packages`, `site-packages`), `/usr/games` and `/usr/local` are empty
inside, unless an engine names a folder with `--ro`.
Each has limits on time, memory, processes and file size, and can write only in its own folder.
An engine runs only after its source, build files and scripts have been read for harmful behavior.
`drivers/checks/<name>.md` records who read what, by checksum, and what was found.
