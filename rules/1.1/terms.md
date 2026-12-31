# Terms: who does what

**Engine** plays `e2e4`  **Driver** changes the format and passes it on  **Engine** reads `e2-e4`  **Wedge** watches the game

Here a pawn moves from e2 to e4. The driver lets two engines play each other, even when they write their moves differently. A wedge can watch at the same time.

If a driver or wedge checks or repairs moves for an engine, that work counts as part of the engine.

### Engine

The program being sorted. It works out the legal moves by itself and chooses one. Its tier depends on what it does in our tests and games, and on what its source shows.

### Driver

The program that runs the engine. It passes text between the engine and whatever the engine is playing. Apart from preparing positions and translating moves, it needs no knowledge of chess.

### Wedge

Any other tool that connects to a game, such as a live board, a log or a program that rates players.

### <a id="term-marker"></a>Marker

Our own program for testing engines. It plays the test games, checks every move and every result an engine reports, and writes a scorecard. [It will also work out the Elo rating.]

### Test position

A position from our tests. We play a short game that leads to it and then ask the engine for its move.

### Complete game

A game from the normal starting position that is played until it is over.

### Ruling

A statement by the engine that the game is over or drawn, such as “checkmate” or “draw”. It can be right or wrong.

### Invalid result

Anything an engine does in a test or a game that breaks a rule we test, such as an illegal move or a wrong ruling.

## Chess terminology

### Castling

The king moves two squares along its own back row toward a rook of its own color, and the rook moves to the square the king passed over. This can be done toward the nearer rook (kingside) or the farther one (queenside). Neither piece may have moved before, the squares between them have to be empty, and the king must not start in check, cross an attacked square or end up on one.

### Double step

A pawn may move two squares forward on its first move, if both squares are empty.

### En passant

A pawn that has just advanced two squares can be captured by an enemy pawn beside it, as if it had moved only one. This is only possible on the very next move.

### Promotion

A pawn that reaches the far side of the board becomes a queen, rook, bishop or knight.

### Check

The king is attacked. The player has to end the attack with the next move.

### Pin

A piece stands between its own king and an attacker, so it must not move off that line.

### Checkmate

The king is attacked and no legal move can save it. The game is lost.

### Stalemate

The player to move has no legal move, but the king is not attacked. The game is drawn.

### Repetition

The same position has occurred several times. From the third time on, the player to move may claim a draw.

### 50‑move rule

The player to move may claim a draw when the last 50 moves of each side were made without a capture or a pawn move.

### Dead position

No series of legal moves could lead to checkmate. The game is drawn.

### <a id="term-table"></a>Table

A list of numbers that an engine looks up when it compares moves, such as how much a knight is worth on each square of the board.

### <a id="term-opening"></a>Opening book

A stored list of good moves for the start of a game. The engine plays them without working them out.

### <a id="term-endgame"></a>Endgame table

Stored answers for positions with only a few pieces left. The engine looks up the best move instead of working it out.

### Mistake

A legal move that makes the player’s own position worse. It is weak play, not a broken rule, so it does not affect the tier of an engine.

### Elo

A number for playing strength. The bigger the gap between two players, the more often the stronger one wins.

### Stockfish

A very strong, free chess engine that can be set to play at a chosen rating. We measure other engines against it.

### FIDE

The International Chess Federation, which publishes the Laws of Chess.

## Digital systems reference

### Language

The programming language an engine is written in, such as C, Python or JavaScript. We rank size separately for each one.

### Syntax

The rules for writing code in a language. They decide what a comment looks like, for example.

### <a id="term-deterministic"></a>Deterministic

A deterministic program always does the same thing when it is given the same input. Many engines are not deterministic, because they use random numbers or the clock.

### Byte

The unit for the size of a file. A plain letter, digit or space is one byte.

### Source code

The program as text, in the form that the compiler or interpreter reads. This is what we count.

### <a id="term-comment"></a>Comment

A note in the source code for people to read. The computer skips it, so we do not count it, unless the program makes use of it.

### Library

Ready-made code that a program can use. The standard library comes with the language and does not count, unless it knows about chess. Any other library counts in full.

### <a id="term-network"></a>Neural network

A large set of numbers, learned from many games or positions, that an engine can use to judge a position. The numbers are often kept in a separate file.

### Assembly

A language very close to machine code, written so that people can read it. Each line is usually one instruction for the processor.

### Machine code

The instructions a processor runs directly, stored as numbers. It is usually much smaller than source code, so we show it in its own category.

### <a id="term-compiler"></a>Compiler and interpreter

The programs that turn source code into something a computer can run. A compiler does it once, in advance. An interpreter does it while the program runs.

### <a id="term-static"></a>Static analysis

Reading the source code to find out what a program does, without running it. It is also called SAST, short for static application security testing, a name that comes from software security.

### <a id="term-dynamic"></a>Dynamic testing

Running a program and watching what it does. For us, this means test positions and complete games. It is also called DAST, short for dynamic application security testing.

### <a id="term-checksum"></a>Checksum

A short string of characters worked out from a file. If the file changes, the string changes too, so it shows exactly which file we tested.

### Protocol

The messages an engine uses to talk to other programs. UCI is the most common one.
