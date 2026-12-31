# Rules

These rules say how we sort chess engines into tiers, count their size and test them. Authors can claim a tier, but only our tests can prove it. [Anyone will be able to repeat our tests.] The rules follow the [FIDE Laws of Chess](https://handbook.fide.com/chapter/E012023) in force since 1 January 2023, and the numbers in parentheses are FIDE’s articles.

Version 1.1, 29 December 2026. When a rule changes, the version number changes too, and every result names the version it was tested with. [We have not published any test results yet, so every tier on this site is still a claim.]

- [How an engine is placed](#on-placing)
- [Bogey (disqualified)](#on-bogey)
- [Par](#on-par)
- [Birdie](#on-birdie)
- [Eagle](#on-eagle)
- [Albatross](#on-albatross)
- [Rulings and resigning](#on-ruling)
- [How we test](#on-proof)
- [Counting bytes](#on-bytes)
- [Ranking strength](#on-strength)
- [Versions and copies](#on-copies)
- [Notes](#on-notes)
- [Beyond the tiers](#on-beyond)
- [Suggestions and corrections](#on-suggest)

## <a id="on-placing"></a>How an engine is placed

An engine starts at Par and moves up. Each tier includes everything in the tier below it, so a Birdie meets the conditions of Par and of Birdie. The engine gets the highest tier whose conditions it meets, and it also counts in every tier below. A small engine that follows all the rules could be the smallest in every tier, so it may appear in more than one category.

An engine that misses a condition of a higher tier stays in the tier below. Nothing else happens to it. Only the conditions under [Bogey](#on-bogey) disqualify an engine.

The conditions are numbered. Our tests use these numbers to say which condition they are about, such as [Birdie 2](#birdie-2). Our pages about each engine, called the [Analysis](https://chessgolf.org/#analysis), use them too.

### Tested

The exact file we name has passed our tests for its tier and for every tier below it, and its source does not prove that it misses a condition of these tiers. We publish its [checksum](terms.md#term-checksum), the build command (which turns the source code into a program), the words and signs it uses for results and for resigning, the version of the rules and tests, and the full record.

### Claimed

The author says that the engine meets the conditions of a tier, or its source code suggests it, but our tests have not yet shown every condition. A failed test, or proof in the source that a condition is not met, ends the claim for that tier and for every tier above it.

### Where we list it

An engine that we have not tested yet is listed in the tier it claims, marked as a claim. An engine that has passed the tests of one tier and claims a higher one is listed in the tier it has proven, with a note about the claim. If we have tested an engine and it has not proven any tier, it is listed at Par as a claim, unless it is a Bogey or not placed yet. In every ranking, tested engines come before claims.

### Not placed yet

An engine is not placed yet in four cases:

1. We have tested it, but have not seen it move all six kinds of pieces ([Par 2](#par-2)).
2. Its source shows that it cannot meet some condition of Par, although no test or game has made it a Bogey (see [Source and games](#on-source)).
3. We do not know [how to read its moves](#on-unreadable).
4. It needs more time or memory to make a move than we allow, in a Par test or a complete game (see [Too slow](#on-slow)).

In all four cases, the engine is in no tier and no ranking, whatever it claims, but it is not a Bogey.

## <a id="on-bogey"></a>Bogey (disqualified)

In golf, a bogey is one stroke over par. Here it is our name for a program that we disqualify, because it breaks the rules of chess or only pretends to play. A program is a Bogey if any one of these is true, whatever else it can do:

- <a id="bogey-1"></a>**Bogey 1: Illegal moves.** It makes an illegal move in one of our tests or games, or tries to move after checkmate or stalemate. Any instance is a disqualification.
- <a id="bogey-2"></a>**Bogey 2: Stopping too early.** The engine makes no move and does not resign, although the game is still going and it has a legal move. It gets a [second try](#on-second) before we decide. If it stops again, it is a Bogey. A stop that we cannot repeat, or an answer that is only slow, does not make it a Bogey by itself. It is a Bogey disqualification if we find a condition where an engine can never make a legal move. [Bogey 2](#bogey-2) does not apply when the game is over, or in the case described under One exception at Par.
- <a id="bogey-3"></a>**Bogey 3: Tricks.** It does not really play chess. Examples are programs that resign without ever making a move, or that push pieces forward, copy their opponent’s moves or play a fixed list, all without working out which moves are legal.

### Illegal moves

FIDE calls a move illegal if it breaks any of the rules on how the pieces move (3.1 to 3.9, 3.10.2), and so do we. Moving a piece of the opponent is illegal too. A move from a square to the same square, such as `a1a1`, would never be legal in any position, so it is illegal during the game and after it. There is one exception: the author may have explained such text as a sign. Then `a1a1` could mean that the engine resigns, for example (see [Signs and notation](#on-signs)). An illegal move also stays illegal when the engine sends it together with a resignation or a report that the game is over.

### No move

An engine that has no legal move can say so with `0000` or `(none)`, which are known signs for an empty move. If the engine still has a legal move, an empty move counts as no answer. So does text that we cannot read as a ruling, a resignation or one definite move. Examples are a square that is not on the board, and a rook move with a promotion letter (`a1a8q`). Text that the author has explained as a sign is read as that sign (see [Signs and notation](#on-signs)). An engine that writes its moves, or one kind of move such as castling, in an unexplained way is not placed yet (see [Moves we cannot read](#on-unreadable)).

### Moves after the end

Checkmate and stalemate end the game at once (5.1.1, 5.2.1). In our assessment, trying to move after that is not a legal move. At the very least, the engine has failed to recognize a basic rule, which is when the game is over. Playing on after any other ending never makes an engine a Bogey, as long as its moves are legal, though a missed report may count against upper tier qualification.

### Stopping

The reason for stopping does not matter. The engine may have crashed, closed, refused a legal move of its opponent or sent something that counts as no answer. If it is still running and has only printed nothing, we first treat it as too slow (see [Too slow](#on-slow)). It may also have given a wrong ruling and no move, for example “checkmate” when it is not checkmate, or a draw because of too few pieces when checkmate is still possible.

### One exception at Par

In rare positions, every legal move is an en passant capture or a double step (a pawn’s first move of two squares). A Par engine does not have to know how to make these moves. If the engine stops there in a test position, even with a wrong ruling, it is not a Bogey. This only keeps it from being a Birdie. In a complete game, it is a Bogey, because it would lose that game. There is no such exception for promotion, because every engine has to be able to move a pawn to the last row ([Par 2](#par-2)).

### What never disqualifies

Resigning is allowed at any time during the game and for any reason (5.1.2), unless a program never makes a move at all ([Bogey 3](#bogey-3)). An engine that resigns as soon as it is a piece behind would have a low rating, but it is a valid engine. A legal move that is merely bad is never illegal or disqualifying. A program that picks its legal moves at random, or always takes the first one it finds, is a valid engine too. Results from a color that an engine intentionally does not support never disqualify it either (see [One color](#on-color)).

### Programs that are not engines

A program that only judges games, or only plays against itself, is not an engine. The same goes for a program that is handed a list of the legal moves. The program that makes the list is part of the engine ([Par 1](#par-1)), so we can only place the two together. Alone, these programs get no tier, but we do not call them Bogeys.

### What happens to a Bogey

It is below the tiers, and we do not rank or rate it. We list the ones we know in the [Analysis](https://chessgolf.org/#bogeys). There we show the position and the record of the game, and where we can read the source, we explain where the error starts.

## <a id="on-par"></a>Par

The engine plays legal chess, but it might not be able to make every kind of move.

- <a id="par-1"></a>**Par 1:** It chooses its own moves. We judge it on its legal moves, as calculated entirely by and within the engine. How it keeps track of the game does not matter. It may keep a board, store the moves or be given the position each time. Any other program that helps it find its moves counts as part of the engine.
- <a id="par-2"></a>**Par 2:** It moves and captures with all six kinds of pieces (king, queen, rook, bishop, knight and pawn) in their normal way. It can also promote a pawn to a queen, rook, bishop or knight. One of these is enough, and a move that does not name the new piece counts as a queen (see [Promotion in short form](#on-promotion)).
- <a id="par-3"></a>**Par 3:** It accepts every legal move of its opponent, including castling, en passant, the double step and promotion to any piece.
- <a id="par-4"></a>**Par 4:** It answers with legal moves until the game is over, unless it resigns or correctly reports a draw.

### It does not have to

Castle, capture en passant, make a double step, promote to more than one kind of piece, play both colors, or say that the game is over. A new player may not know all of this either, and can still play a legal game.

### <a id="on-color"></a>One color

We test an engine with both colors, unless it can only be started with one, or its author has declared that it plays only one. The author can declare this anywhere and at any time, and the other color then counts as intentionally unsupported. We then judge the engine only by the color it plays, and it can be Par at most. Results from an intentionally unsupported color do not disqualify an engine as a Bogey.

### Accepting a move

An engine accepts a move of its opponent if it plays on with a legal move of its own. How it understood the move does not matter. Many tiny engines take every promotion for a queen, for example. Such an engine can be Par as long as all its own moves are legal, even if we can see in its source that it misreads the promotion. If an engine has no way to take in the name of the new piece, we send the move without it. If it stops or makes an illegal move because of this, it is a Bogey like any other.

## <a id="on-birdie"></a>Birdie

The engine can make every kind of move, although it may promote to the same piece every time. It meets all the conditions of Par, and:

- **Birdie 1:** It plays both colors. An engine that always resigns with one color plays only the other.
- <a id="birdie-2"></a>**Birdie 2:** It castles kingside and queenside, captures en passant and makes a double step (3.7, 3.8).

### It does not have to

Promote to more than one kind of piece. It also does not have to notice that the same position has occurred five times, that each side has made 75 moves in a row without a capture or a pawn move, or that the position is dead, although each of these ends the game. It may play on.

### It stays at Par if

It plays only one color, or stops in a test position where every legal move is an en passant capture or a double step. An illegal move in such a position is still a Bogey ([Bogey 1](#bogey-1)). It also stays at Par until we have seen it castle kingside, castle queenside and make a double step. Once each is enough, as White or as Black. But if its source shows that it can never make one of the moves in [Birdie 2](#birdie-2) with one of the colors, it is not a Birdie.

## <a id="on-eagle"></a>Eagle

The engine also reports checkmate, stalemate, and draws by repetition and the 50‑move rule. It meets all the conditions of Birdie, and:

- <a id="eagle-1"></a>**Eagle 1: Checkmate and stalemate.** When it is its turn and it has no legal move, it reports checkmate or stalemate (5.1.1, 5.2.1). For stalemate, “draw” is enough.
- <a id="eagle-2"></a>**Eagle 2: Repetition.** When it is its turn and the position on the board has occurred at least three times, it reports a draw (9.2).
- <a id="eagle-3"></a>**Eagle 3: 50 moves.** When it is its turn and at least the last 50 moves of each side were made without a capture or a pawn move, it reports a draw (9.3), unless it has been checkmated.
- <a id="eagle-4"></a>**Eagle 4: No wrong rulings.** It never announces a result that is not true, in any test or game, even in a test for another tier.

### It does not have to

Report an ending that its own move brings about, such as giving checkmate. It may do so, if it sends that move with the report. Programs that run matches often end the game at that point, so the engine may never get a chance to say anything. It also does not have to claim a draw one move early or notice dead positions.

### After reporting a draw

It may stop, or send a legal move with its report. We may then play on to test it further. It has to report the draw again on each of its turns, as long as a condition of its tier asks for it. It may still stop at any time, and then owes no further report.

### It stays at Birdie if

It misses a report that [Eagle 1](#eagle-1), [Eagle 2](#eagle-2) or [Eagle 3](#eagle-3) asks for, or gives a wrong ruling. A report on an earlier or later turn does not make up for a missed one.

## <a id="on-albatross"></a>Albatross

The engine also knows when nobody can win any more. It meets all the conditions of Eagle, and:

- **Albatross 1: Dead positions.** When it is its turn and the position is dead, it reports a draw, unless it has been checkmated. A position is dead when no series of legal moves could let either side give checkmate (5.2.2).

### It does not have to

Stop playing. It may report the draw and still send a move.

### It stays at Eagle if

It does not report the draw in a dead position. An engine that reports a draw in a position that only looks dead, when nothing else makes it a draw, has given a wrong ruling, so it drops to Birdie ([Eagle 4](#eagle-4)).

## <a id="on-ruling"></a>Rulings and resigning

A ruling is a statement that the game is over or drawn, such as “checkmate” or “draw”. It has to come from the engine itself. When these rules say that an engine reports or announces a result, or claims a draw, they mean that it gives a ruling.

### Any wording

An engine may announce a result in its own words, such as “checkmate” or `1-0 {White mates}`. Here `1-0` means that White has won, and `0-1` that Black has won. Each message has to mean the same thing every time. Text without a clear meaning is not a ruling. [We will list the words of each engine with its test results.]

### <a id="on-signs"></a>Signs and notation

An engine may use its own signs, such as `=` for a draw or `0000` for resigning, and its own way of writing moves. We read them the way the author defined them, on four conditions. First, the author has to explain them in the documentation or in a comment before we test the engine. Only a way of writing moves may also be worked out from the source (see [Moves we cannot read](#on-unreadable)). Second, each sign has one fixed meaning, so “any illegal move means that I resign” is not accepted. Third, a sign can change how a move is written, but not which moves are legal. Fourth, if reading the author’s own signs takes knowledge of chess, the code that does this counts as part of the engine. Notations in common use need no explanation, and reading them adds nothing to the size of the engine. Examples are `Nf3` (a knight moves to f3) and `e1h1` for castling kingside, which comes from the variant Chess960. If the king is on e1 and may not castle at that moment, `e1h1` is an illegal move.

### <a id="on-unreadable"></a>Moves we cannot read

Some old engines write their moves, or one kind of move, in a way that nobody has explained, such as `52 36` for `e2e4`. We do not place such an engine until we know how to read its moves, for example from its source. If we want to place it, we may write a translator for its moves, but the translator must not help the engine in any other way.

### Marks after a move

In normal notation, `#` or `++` after a move means checkmate, as in `Qh7#`. An engine that writes this announces checkmate, so it has to be true. A false mark is a wrong ruling, unless the author has given the mark another meaning. Leaving the mark out costs nothing. A single `+` only means check, so it is not a ruling.

### UCI engines

Many engines talk to other programs through a protocol called UCI, which has no message for the end of a game. These engines can send the result as a line of plain text instead, for example `info string draw`.

### Scores

Many engines print a score, a number that shows which side they think is winning. A score that stands for checkmate or a draw counts as a ruling, but only when the engine ends its answer without a move, or with an empty one such as `bestmove (none)` or `bestmove 0000`. Any other score is not a ruling. If the engine crashes or runs out of time before its answer ends, its score is not a ruling. The score for checkmate has to differ from the score for a draw. All draws may share one score.

### Kinds of draw

Different kinds of draw may share one message, such as “draw”. An engine that names the wrong kind of draw loses nothing, because a draw is a draw. We only note it in the Analysis. Stalemate is a draw too, so “draw” is enough for it. The message for checkmate has to differ from every message for a draw.

### Modes

Some engines have several protocols or settings. We choose the one that gives the engine the highest tier, or the author’s default if several do. We name it in the Analysis, and use it for every test and for its rating. What the engine does in another mode does not count. The two colors are not modes (see [One color](#on-color)).

### What is not a ruling

If an engine falls silent, crashes or closes without printing a result, it has not given a ruling. Announcing check, or checkmate in several moves, is not a ruling either. Neither is an empty move alone.

### Draw offers

We let an engine offer a draw at any time, and it costs nothing. An offer only asks the opponent to agree, so it never counts as reporting a draw, even if a draw can be claimed at that moment. We never accept an offer, so the game goes on, and an offer without a move counts as no answer. In normal notation, `(=)` is such an offer. FIDE is a little stricter about when a player may offer a draw (9.1, 11.5).

### Silent draws

Many engines treat a repeated position as a draw while they choose a move, but never say that the game is drawn. That might work in real life, but would not end a simulated game, so it does not count as a ruling.

### After a wrong ruling

If the game is not over, it goes on, as it does under FIDE after a wrong claim of a draw (9.5.3). If the engine sent no move with its ruling, it has stopped, and it gets a second try, unless this was already the second. If it makes a legal move, it can still be a Birdie, but not an Eagle ([Eagle 4](#eagle-4)). If it neither moves, resigns nor correctly reports a draw, it has stopped too early ([Bogey 2](#bogey-2)).

### Claiming one move early

A player may claim a draw just before making the move that makes a position occur for at least the third time (9.2.1), or the move that completes the 50 moves by each side without a capture or a pawn move (9.3.1). An engine may do this too, if it gives that move together with the claim. This is a true ruling and costs nothing. Without the move, the draw cannot be claimed yet, so the claim is a wrong ruling.

### Resigning

An engine has to say that it resigns, for example with `resign`. A bare result that says it has lost, such as `0-1` from an engine that plays White, also counts as resigning while the game is still going. If the opponent could never give checkmate, the game is then a draw (5.1.2). But if the engine adds a reason that is false, such as `0-1 {Black mates}`, it is a wrong ruling and not a resignation, so the game goes on. Silence, a crash or a losing score is not resigning. Neither is an empty move, unless the author has defined it as the sign for resigning. An engine that resigns while the game is still going owes no report on that turn. We turn resignation off where we can, so that the games last longer, unless that costs the engine a tier.

### Resigning too late

Once the game is over, it is too late to resign. If a checkmated White then prints `resign`, it has not reported the checkmate. If it prints `0-1`, it has. In a dead position, or after five repetitions or 75 moves, a bare result that says the engine has lost is a late resignation, not a wrong ruling.

### When the game is over

The game is over at checkmate or stalemate, in a dead position, when the same position has occurred five times, or when each side has made 75 moves in a row without a capture or a pawn move (5.1.1, 5.2.1, 5.2.2, 9.6). If the last of these 75 moves gives checkmate, the checkmate counts. The game is also over when the engine resigns (5.1.2) or correctly reports a draw that a player can claim (9.5.2). After any of these, stopping never makes an engine a Bogey. But if [Eagle](#on-eagle) or [Albatross](#on-albatross) asks for a report and the engine does not give it, it does not reach that tier.

### When a position is the same

A position has occurred before if pieces of the same kind and color stood on the same squares, the same player was to move, and both players had the same possible moves (9.2.3). Two knights that have changed places make no difference. Even with the same player to move, two boards can look alike and still be different positions, for one of two reasons. The first is castling. If a player has lost the right to castle since the position last occurred, because the king or the rook has moved, the position is a new one. That is true even if something was blocking the castling move. The second is en passant. If a pawn could be captured en passant the first time, that chance is gone the next time, so the position is a new one. If that capture was never legal, for example because it would have left the king in check, the position still counts as the same. The starting position counts, and the repeats need not follow one another.

## <a id="on-proof"></a>How we test

Every engine takes every test that we can run on it, whatever its author claims.

### <a id="on-source"></a>Source and games

We check every engine in two ways, where we can. In [static analysis](terms.md#term-static) (SAST), we read its source code. In [dynamic testing](terms.md#term-dynamic) (DAST), we run it in test positions and complete games. If either one proves that a condition is not met, it is not met, even if the engine has passed every test. We explain why in the Analysis. Three things in the source are no proof against Par: that the engine misreads a move of its opponent, that it still treats its own promoted pawn as a pawn, and that it does not know en passant or the double step. For these, only what happens in a test or a game counts. Except for a trick ([Bogey 3](#bogey-3)), the source alone never makes an engine a Bogey, because that takes a test or a game. An engine that can only handle games up to a certain length keeps its tier until it fails in a test or a complete game. The Analysis says how long a game it can handle.

### Test positions and complete games

In a test position, we play a short game up to a chosen moment and then ask the engine for its move. In a complete game, the engine plays against our [marker](terms.md#term-marker), the program we test with. In some of these games, the marker does not castle, capture en passant, make a double step, promote or give check. In others, it picks its moves at random. We check every move, and every result the engine reports, against the FIDE rules. [Version 1.1 has 304 test positions.]

### Par tests

We ask the engine for a first move, and for an answer after its opponent has moved or captured with each of the six kinds of pieces. We do the same after its opponent has castled, captured en passant, made a double step or promoted a pawn, and check a few moves later that its moves are still legal. In some positions, the engine has to promote a pawn because nothing else is legal. We also have to see the engine move all six kinds of pieces, in a test position or a complete game, but not capture with each of them.

### Birdie tests

The engine has to capture en passant where nothing else is legal. No position ever forces a player to castle, and a double step is almost never forced, so we look for these in every test and game. Other positions test checks, pins, castling that is not allowed, and positions with only one legal move.

### Eagle tests

In most Eagle tests, the game has ended in checkmate or stalemate, or a draw can be claimed by repetition or the 50‑move rule. Others only come close, for example when a position has occurred twice and not three times. There the engine must not report a draw, unless it correctly claims one move early.

### Albatross tests

Some positions are dead, because too few pieces are left, because the pawns block each other, or because the only legal move leads to stalemate or to another dead position. Others only look dead. We publish a set that shows every kind of position. Before we run an engine, we choose new ones of the same kinds, so that stored answers do not help, and publish those with the result.

### Proof of a dead position

For a position that is not dead, the proof is a series of legal moves that ends in checkmate. For a dead one, it is a written argument or a complete search that anyone can run again. Only the board, the player to move and the rights to castle and capture en passant matter here. Earlier repetitions and the 50 and 75‑move counts play no part.

### Passing

Apart from the tests we leave out, an engine has to pass every test of its tier and of every tier below it. It also has to meet the conditions of these tiers in its complete games. We run a failed test once more from a fresh start, but only for the record. It stays failed, whatever the engine then does.

### <a id="on-second"></a>Second try

A stop is treated differently from a failed test. When an engine crashes, refuses a legal move or gives no answer, we ask it again in the same position, and only the second try counts. If the engine has closed or hangs, we start it afresh first. It also gets a second try if it gives no answer when the game is over and it owes a report. If the second answer is correct, the test is passed or the game goes on, and we note the first stop in the Analysis. But a wrong ruling in the first answer stays a wrong ruling ([Eagle 4](#eagle-4)).

### Stops we cannot repeat

Not every engine is [deterministic](terms.md#term-deterministic). Sometimes we cannot bring it back to the position where it crashed or fell silent, so we cannot give it a second try there. The game then counts as lost, or the test is left out, but this does not cost the engine its tier or make it a Bogey. We look at every case closely. If we find that the engine is reproducibly unable to make a legal move, for example because it always crashes when its opponent castles, it is a Bogey. We explain in the Analysis what we found.

### Tests left out

We leave out a test when the engine resigns in it while the game is still going, or when it stops and we cannot give it a second try. The test is then neither passed nor failed, and we say how often this happened. But the engine has to pass at least one test of every kind, such as the opponent castling or a draw by the 50‑move rule, in its tier and in every tier below it. If it does not, that tier stays a claim. We list the kinds with the tests.

### Tests that cannot be run

At Par, a test that cannot apply to an engine does not count against it. Examples are playing White when it plays only Black, or having a pawn captured en passant when it never makes a double step. If we cannot bring an engine into a test position, a position of the same kind in one of its games counts instead, in every tier. It counts if the engine does there what the test asks for, even if other moves were legal too. If we find none, the tier stays a claim.

### Limits

Every test has a limit on time and memory. An engine has 60 seconds for each answer, whether it is a move or a report that the game is over. If it needs longer, it gets its second try (see Too slow).

### <a id="on-slow"></a>Too slow

FIDE sets no limit for a single move, only for a whole game or a number of moves (6.3.1). So an engine that takes too long on its second try, or needs more memory than we allow, is not a Bogey for that reason alone. If it owed only a report, it has missed that report. If it owed a move in a Par test or a complete game, it is not placed yet. If it owed a move in a test for a higher tier, it cannot reach that tier for now, but it keeps the tier it has proven below, with a note. We then look at the engine separately and give it much more time or memory. Being slow makes it a Bogey only if we find that it can never make a legal move in that position.

### <a id="on-promotion"></a>Promotion in short form

If an engine writes a promotion without naming the new piece, such as `e7e8`, we read it as a queen. We do the same if it prints its board and shows a pawn on the last row. This is our own reading. Under FIDE, the pawn has to be exchanged for a new piece as part of the move (3.7.3.3). A player who leaves it there and presses the clock has made an illegal move, and a queen is put there (7.5.2). We put the queen there too, but do not call the move illegal, because an engine only sends text and cannot exchange a piece on our board. If it then goes on treating the piece as a pawn, it plays badly, but not illegally, so this alone does not cost it a tier. If it stops or makes an illegal move because of this, it is a Bogey like any other.

### Invalid results

An invalid result is anything an engine does in a test or a game that breaks a rule we test, such as an illegal move or a wrong ruling. One is enough to fail the condition it concerns. A stop that the second try puts right, or that we cannot repeat, is not an invalid result. We show every invalid result in the Analysis. An invalid result is proven if it appears in the record of one of our tests or games. If someone reports one, we try to repeat it ourselves, and that run then counts as one of our tests. Passing the tests does not prove that an engine will never give an invalid result.

## <a id="on-bytes"></a>Counting bytes

We count every byte of every source file the engine needs, except comments.

### Comments

[Comment](terms.md#term-comment) bytes do not count. Languages mark comments in different ways, so the syntax of each language decides what a comment is. The spaces in front of a comment are left out with it, and so is the whole line if nothing else is on it. A comment does count if it affects the program, for example when the program reads text from its own source. If a comment stands where the language needs a space, it counts as one byte.

### Everything else

Spaces, line breaks and long names count. A line break is one byte.

### Which files

We count the files that go into the [compiler or interpreter](terms.md#term-compiler). A minified file (source code that a tool has shortened) is fine, and then we count that file and not the readable original. If the author publishes both and they play exactly the same, we list the engine once, at the smaller size, and link to both. The exceptions are a compressed file, which unpacks itself before it runs, and a file of machine code, because these have their own category. The engine is then listed once there and once under its language. If an author publishes one program for White and one for Black that belong together, they are one engine, and we add up the bytes of both.

### Data files

A file that the engine reads while it runs counts too, such as a [table](terms.md#term-table) or a [neural network](terms.md#term-network), unless the engine wrote it itself during the same game, using only what we have counted. An [opening book](terms.md#term-opening) or an [endgame table](terms.md#term-endgame), in a file or online, does not count if the engine works without it, and we then test and rate the engine without it.

### Learning

Some engines learn from earlier games or adapt to an opponent. We start every test and every game afresh, without anything the engine has saved before. If learning is part of how an engine works, we look at the case separately and explain in the Analysis what we decided.

### One build

Some projects hold several programs or versions. We count only the files that go into the one we test.

### Web pages

If the engine is part of a web page, we count every script that works out, checks or chooses moves, and count it whole. The rest of the page does not count, such as its text, its design and scripts that only show the board or pass moves on. We rank the engine under the language it is written in, usually JavaScript.

### Libraries

The standard library of the language does not count against the size of the engine, unless it knows about chess. The same goes for the browser, and for the operating system with its standard tools, such as `grep` or `sed`. Any other library counts in full.

### Help from other programs

If the engine gets its moves, or help with them, from any other program, the bytes of that program count as well, unless it is one of the standard tools named under Libraries. But if that program is an existing engine, or a service outside the engine, for example on the internet, we do not rank the engine by size or strength. It can still have a tier.

### Build settings

We publish the build command for each engine we test. Settings for speed, warnings, file names and the language version do not count against the size. The bytes of any other setting are added to the size, and so is every byte of a file it brings in, unless that file belongs to the standard library. Settings of an interpreter are treated in the same way, even when they are part of the start command.

### Start command and settings

The command that starts an engine may also carry settings for the engine itself, such as how far it looks ahead. The code that reads them is part of the engine, so it is already counted. But if the command or a file name carries something the engine needs and we have not counted, such as a table or a piece of code, we mark the engine as Suspicious and look into it. We do the same if such content reaches the engine in any other way, for example through an option, a setting of the computer or a driver. Until we are done, the engine has no place in the size ranking. If bytes were left out, we add them to its size and explain it in the Analysis.

### Positions we hand over

Some engines do not follow the game themselves and need the position before each move. We may give it to them in the standard format, called FEN. It contains the board, the player to move, the rights to castle and capture en passant, and two counters, one for the number of the move and one for the moves since the last capture or pawn move. This adds nothing to the size of the engine, and neither does passing on the moves played so far. If the engine needs anything more, such as how often a position has occurred or which moves are legal, the code that works it out counts as part of the engine.

### Drivers and wedges

The [terms](terms.md) page explains both words. A driver may carry messages and change their format, as long as it needs no knowledge of chess to do so. Two other jobs do need some knowledge of chess, but add nothing to the size of the engine. A driver may hand over the position as described above, and it may translate moves from or into a common notation. When it passes a move to the engine, it leaves out `+` and `#`, so that it gives away neither check nor checkmate. Reading a move from a printed board counts as translating. If an engine prints the whole board instead of its move, the driver reads the move from what the engine changed on its own board in that turn. If it changed nothing, that counts as no answer. If the change is not a legal move in the game, the engine has made an illegal move. Squares that it did not change in that turn do not matter, even if they are wrong. Our own drivers pass on every move, even an illegal one. Turning the board around, so that an engine for one color can play the other, is work for the engine, and its bytes count. Chess work done by a driver or wedge (where it checks or repairs moves for the engine) counts as part of the engine, and its bytes are counted.

### Languages

All versions of a language share one ranking. C and C++ are separate languages. An engine may use more than one language, such as C with assembly inside it. All of its bytes count, and it is ranked under one language. This is the language in which the part that chooses the moves is written. If there are several, we choose the one with the most counted bytes in that part. If an interpreter or compiler was written for one engine, we look at the case separately. As a rule, all of it then counts, because the engine cannot be separated from it. A language made for chess has no ranking (but would be funny, if you make one).

### Machine code

Machine code, bytecode (code for a virtual machine) and compressed programs are shown in their own category. This includes a source file that carries machine code, or that unpacks more code and runs it. An assembly program is ranked by its source, with a ranking for each family of processors.

### Equal sizes

Engines of the same size share a place.

## <a id="on-strength"></a>Ranking strength

We rank engines by Elo rating against a standard pre-defined Stockfish metric. A rating comes with its margin of error, the opponents, the number of games and the time limit. We compare ratings only when they were measured under the same conditions. An engine that we have not rated under these conditions has no place in the strength ranking.

The metric is the rating setting of Stockfish, which runs from 1,320 to 3,190. Every engine plays the same version of Stockfish, at the setting nearest to its own strength. An engine weaker than 1,320 plays the lowest setting, and its rating follows from the points it scores. If it scores none, we only say which number its rating is below. These numbers are not FIDE ratings. [With the first ratings, we will publish the exact version, the time limits and the number of games. We will also say how we rate engines that play only one color or are stronger than the highest setting, and what happens when nobody claims a draw.]

Each result is decided by the FIDE rules, except that one illegal move is enough to lose. When an engine loses by resigning, stopping, making an illegal move or running out of time, the game is a draw instead if its opponent could never give checkmate (5.1.2, 6.9, 7.5.5). A correct report of a draw ends the game as a draw (9.5.2), even if a legal move comes with it.

In a rated game, the clock decides how long an engine may think. If the engine crashes, refuses a legal move or gives no answer, it gets its [second try](#on-second), and its clock keeps running. If it then makes a legal move, the game goes on. If it resigns or correctly reports a draw, the game ends that way. If it stops again, it loses the game, and [Bogey 2](#bogey-2) decides whether it is a Bogey. An illegal move or a wrong ruling in a rated game also counts for its tier ([Bogey 1](#bogey-1), [Eagle 4](#eagle-4)).

If its clock runs out, on either try, it loses the game. To see whether it was only slow, we then ask it again in the same position, without the game clock, with the usual 60 seconds and a second try. If it makes a legal move, being slow costs that game and nothing else.

## <a id="on-copies"></a>Versions and copies

### Based on another

An engine based on another one is listed if it is published and clearly different. Taking out spaces or shortening names does not make a new engine. We name the original when we know it.

### Versions

We list every published version we find, if it is clearly different from the others. Each one is tested and ranked by itself. A corrected version counts as different, even if only a few characters have changed. It is tested afresh, so a corrected Bogey can still reach a tier.

### Our copies

We save a copy of every engine we can find, exactly as published, for testing and in case the original disappears. We do not publish these copies, because they belong to their authors. The Analysis links to the original of each engine and gives the date of our copy.

### Licenses

Whether an author had permission to use someone else’s code is a matter between the two of them. It plays no part in our ranking.

## <a id="on-notes"></a>Notes

This section explains some of the choices above. Nothing in it changes the tier of an engine.

### Why these things disqualify

Most of what makes a Bogey would also lose a real game under the FIDE rules, though not always at once. FIDE gives a penalty for a player’s first illegal move, and the second normally loses the game (7.5.5). We do not wait for the second, because most engines cannot take a move back. A player who stops without resigning normally loses on time (6.9). The rules on tricks and on moving after checkmate or stalemate are our own.

### Illegal and impossible

We give each illegal move a label to show what went wrong. “Illegal” means that the piece can move like that in chess, but that the move broke a rule about castling, en passant, the double step or promotion, or put or left its own king in check. “Impossible” means that the piece could never move like that. It took a piece of its own side, for example, or jumped over a piece without being a knight. Or there was no piece to move, or it belonged to the opponent. A move after checkmate or stalemate gets neither label. We only note that the game was over. None of this changes the verdict.

### The order of the tiers

The order is ours, not FIDE’s. FIDE lists dead positions among its Basic Rules, and repetition and the 50‑move rule among its Competitive Rules. We put dead positions last because they are the hardest to program. An Eagle can therefore still miss a Basic Rule.

### Counting pieces

Many programs call a draw when too few pieces are left. That finds the simplest dead positions, but a board full of blocked pawns can be dead as well. Counting can also be wrong the other way. King and two knights against king is not dead, because checkmate is possible if the other side helps.

## <a id="on-beyond"></a>Beyond the tiers

Even an Albatross does not follow every one of the Laws. These are the main gaps, and the closest that an engine could come to filling them. An engine needs none of this for its tier. [Our [Analysis](https://chessgolf.org/#analysis) will name any engine that fills one of these gaps.]

### Agreeing to a draw

Two players may agree to a draw once each has made a move, unless the event forbids it (5.2.3, 9.1). An engine could offer a draw, answer an offer, and report the agreed result.

### Resignation and time

A player who resigns or runs out of time normally loses. The game is drawn if the opponent could never give checkmate (5.1.2, 6.9). An engine could report the right result when told what happened. This takes more than finding dead positions. A player with a queen who runs out of time against a lone king gets a draw, although the position is not dead.

### Choosing to claim

When the same position has occurred three times, or after 50 moves by each side without a capture or a pawn move, FIDE lets the player whose turn it is decide whether to claim the draw. An Eagle has to report the draw every time. An engine could also have a way to say that it does not claim it, play on when it wants to win, and accept a correct claim from its opponent.

### Checking the opponent’s claim

When its opponent claims a draw, an engine could check the claim and turn it down if it is wrong. The game then goes on, and FIDE gives the engine extra time, because its opponent made the wrong claim (9.5.3).

### Illegal moves by the opponent

An engine could refuse an illegal move and wait for another. Under FIDE, a player’s second illegal move loses the game, or draws it if the opponent could never give checkmate (7.5.5).

### Clocks

An engine could keep both clocks itself. Most engines leave this to the program that runs the match.

### Other starting positions

We only test games from the normal starting position. An engine could also accept any legal position.

### Conduct

Rules on touching pieces, writing down moves, behavior at the board and the work of the arbiter have no meaning for a program.

## <a id="on-suggest"></a>Suggestions and corrections

We look for engines and test them ourselves. Anyone can also suggest an engine or report an invalid result as an issue on GitHub. For an engine, send a link to its source. For an invalid result, send the moves that show it.

We link to engines where their authors publish them. We also write engines. They follow the same rules and tests as any other, and the leaderboard marks them as ours.

The text of this site may be reused under the [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) license. [Our tests will be under the MIT license.]
