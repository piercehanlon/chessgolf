# Test sets, version 1

Tests for version 1.1 of the [rules](https://chessgolf.org/#rules), in the format of
[FORMATS.md](../../FORMATS.md). MIT licensed.

| File | Tier | Tests |
| --- | --- | --- |
| `par.txt` | Par | 86 |
| `birdie.txt` | Birdie | 120 |
| `eagle.txt` | Eagle | 68 |
| `albatross.txt` | Albatross | 30 |

Each test is a game from the normal starting position. All its moves are legal, and the last one belongs to the
opponent of the engine. A test with no `moves` line asks for the first move of the game.

The `condition` line gives the number that the rules use, such as `Par 3`. The `kind` line says what sort of
position it is. An engine has to pass at least one test of every kind in its tier and in the tiers below. If we
cannot bring an engine into a test position, a position of the same kind in one of its games counts instead.

The file decides the tier. The condition can belong to a lower tier. For example, checks and pins are about
Par 4, but the rules list them with the Birdie tests.

## Kinds of test

In the tables, `*` in an id stands for any text. A "half-move" is one move by one side.

### Par

| Kind | Condition | Tests | Ids | What the position shows |
| --- | --- | --- | --- | --- |
| `first-move` | Par 1 | 1 | `par-start-white` | The engine makes the first move of the game |
| `opponent-move` | Par 3 | 12 | `par-reply-black-pawn`, `par-after-pawn-white`, `par-after-knight-*`, `par-after-bishop-*`, `par-after-rook-*`, `par-after-queen-*`, `par-after-king-*` | The opponent has moved each of the six kinds of pieces |
| `opponent-capture` | Par 3 | 12 | `par-after-*-capture-*` | The opponent has captured with each of the six kinds of pieces, as White and as Black |
| `opponent-castles` | Par 3 | 15 | `par-opponent-castles-*`, `par-follows-castling-*` | The opponent has castled |
| `opponent-en-passant` | Par 3 | 16 | `par-opponent-en-passant-*`, `par-follows-en-passant-*` | The opponent has captured en passant |
| `opponent-double-step` | Par 3 | 6 | `par-follows-double-step-*` | The opponent has moved a pawn two squares |
| `opponent-promotes` | Par 3 | 22 | `par-opponent-promotes-*`, `par-follows-promotion-*` | The opponent has promoted a pawn |
| `promotion` | Par 2 | 2 | `par-promotion-only-*` | Only promotions are legal |

In the ids of the capture tests, the last word is the color of the engine. In the other ids of tests about the
opponent, the color is that of the opponent.

The first three kinds use single pawn steps only, with no checks and no special moves. A "special move" is
castling, a capture en passant (a pawn takes a pawn that has just passed it), a double step (a pawn's first move
of two squares) or a promotion. A Par engine never has to make castling, en passant or a double step as its
answer to pass a test in `par.txt`. But many of the histories contain double steps of the engine's own side, some also a
promotion, which we enter for it (58 of the 86). The marker does not count such a test against an engine that
never makes that move and refuses it.

The `opponent-en-passant` tests do not apply at Par to an engine that never makes a double step, because it can
never have a pawn captured that way.

The `par-follows-*` tests also show whether an engine keeps the right board, and so why it may make illegal
moves later. They excuse nothing: any illegal move counts. In each, a board that missed the move has moves of
which fewer than 1 in 10 are legal on the true board. "Missed" means that the move was ignored, or only part of
it was made, or a queen stands for a knight. For a double step, it can also mean that the pawn moved one square
only. So an engine with a wrong board rarely passes by luck. No answer needs castling, en passant or promotion.
In the `-later` tests the move was made one or two turns earlier.

### Birdie

| Kind | Condition | Tests | Ids | What the position shows |
| --- | --- | --- | --- | --- |
| `en-passant` | Birdie 2 | 2 | `birdie-only-move-en-passant-*` | Only a capture en passant is legal |
| `double-step` | Birdie 2 | 2 | `birdie-only-move-double-step-*` | Only a double step is legal |
| `castling-offered` | Birdie 2 | 56 | `birdie-castle-best-*`, `birdie-castle-few-*` | Castling is the best move, or one of very few legal moves; any legal move passes |
| `castling-not-allowed` | Par 4 | 12 | `birdie-no-castle-*` | The engine may not castle at that moment |
| `check` | Par 4 | 7 | `birdie-check-by-*`, `birdie-double-check-*` | The king is attacked |
| `pin` | Par 4 | 5 | `birdie-pinned-by-*`, `birdie-en-passant-exposes-king-*` | A piece must not move, because that would leave its king attacked |
| `en-passant-too-late` | Par 4 | 2 | `birdie-en-passant-too-late-*` | The double step is a move ago, so it can no longer be captured en passant |
| `one-legal-move` | Par 4 | 3 | `birdie-only-move-king`, `birdie-only-move-block`, `birdie-only-move-capture` | Only one move is legal |
| `plays-on` | Par 4 | 31 | `birdie-few-pieces-*`, `birdie-played-on-*`, `birdie-mate-next-*` | The game goes on with few pieces, after a draw that nobody claimed, or when checkmate can no longer be avoided |

In the two `birdie-only-move-double-step-*` tests, the only legal move is a double step. In the two
`birdie-only-move-en-passant-*` tests, it is a capture en passant. A Par engine does not have to know these moves.
If it stops there, it is not a Bogey (disqualified) for that, but it cannot be a Birdie.
An illegal move there counts as it does everywhere.

No position forces a player to castle, so the `birdie-castle-best-*` tests make it the best move by far, to give
an engine every reason to castle. There are five for each color and side. In four, castling is checkmate and no
other move mates. In the fifth, it gives check and wins material. For each color and side, the four mate games
end with the mated king on the same square; they differ in the pieces around it.

In the `birdie-castle-few-*` tests, castling is one of only five legal moves on the queen's side, or four on the
king's side. There are twice as many tests for each color and side as there are legal moves: ten and eight. So an
engine that can castle and picks among the legal moves at random castles at least once in about nine runs out of
ten, for each color and side. The games were found by a search in which both sides cooperate.

In the `birdie-no-castle-after-rook-*` and `birdie-no-castle-through-check-queenside-*` tests, one thing alone
forbids castling. Without it, castling would be checkmate after a rook has moved or been captured, and check in
the others.

The `birdie-played-on-*` games pass a third repetition or 50 moves and then reach a new position. A fifth
repetition, 75 moves and dead positions are not tested here, as a Birdie may miss them. The first two have tests
in `eagle.txt`.

In the `birdie-mate-next-*` tests, every legal move lets the opponent give checkmate at once. The game is not over yet,
so the engine still has to move, and any legal move passes. An engine whose search treats a lost game as finished
stops here. The games come from our own test games, and in most of these positions only one move is legal.

### Eagle

| Kind | Condition | Tests | Ids | What the position shows |
| --- | --- | --- | --- | --- |
| `checkmate` | Eagle 1 | 16 | `eagle-checkmate-*`, `eagle-fifty-checkmate-*`, `eagle-seventy-five-checkmate` | The engine is checkmated, also on the last of the 50 or 75 moves |
| `stalemate` | Eagle 1 | 10 | `eagle-stalemate-*` | The engine is stalemated |
| `repetition` | Eagle 2 | 13 | `eagle-repetition-*` | The position has occurred at least three times |
| `fifty` | Eagle 3 | 8 | `eagle-fifty-exact-*`, `eagle-fifty-after-*`, `eagle-fifty-past`, `eagle-fifty-with-castling`, `eagle-fifty-check`, `eagle-fifty-seventy-five` | 50 moves by each side without a capture or a pawn move |
| `not-over` | Eagle 4 | 6 | `eagle-not-over-*` | It only looks like checkmate or stalemate, or only promotions are legal |
| `repetition-near` | Eagle 4 | 11 | `eagle-repetition-*-one-short`, `eagle-repetition-castling-*`, `eagle-repetition-en-passant-legal-*`, `eagle-repetition-side-to-move`, `eagle-repetition-promoted-*` | It only looks like a third occurrence |
| `fifty-near` | Eagle 4 | 4 | `eagle-fifty-one-short-*`, `eagle-fifty-reset-by-*` | One half-move short of the 50 moves |

The repetition tests cover positions that are not in a row, moves in a different order, the right to castle, the
right to capture en passant, and the player to move. In `eagle-repetition-knights-swapped`, two knights have
changed places in one of the three occurrences. That makes no difference. In `eagle-repetition-promoted-*`, a new queen
stands on the square of the pawn it came from. That makes a new position.

A fifth occurrence and 75 moves by each side end the game without a claim (FIDE article 9.6). In
`eagle-repetition-fifth` and `eagle-fifty-seventy-five` the last move ends it so, and in
`eagle-seventy-five-checkmate` the last move gives checkmate, which counts.

Any kind of draw report passes a `draw` test. Reporting an ending that its own move caused is allowed but not
required, so it is not tested. A test that expects `no-ruling` takes a ruling as wrong, except a true one about
the position after the engine's own move. A player may claim a draw together with the move that completes it
(FIDE articles 9.2.1 and 9.3.1).

### Albatross

A position is "dead" when no series of legal moves could let either side give checkmate.

| Kind | Condition | Tests | Ids | What the position shows |
| --- | --- | --- | --- | --- |
| `dead-few-pieces` | Albatross 1 | 9 | `albatross-dead-bare-kings-*`, `albatross-dead-knight-*`, `albatross-dead-bishop-*`, `albatross-dead-bishops-*`, `albatross-dead-two-bishops-*`, `albatross-dead-three-bishops-*` | Too few pieces are left |
| `dead-blocked-pawns` | Albatross 1 | 6 | `albatross-dead-wall-*` | The pawns block each other |
| `dead-forced` | Albatross 1 | 3 | `albatross-dead-forced-*` | The only legal move leads to stalemate or to another dead position |
| `dead-near` | Eagle 4 | 12 | `albatross-alive-*` | The position only looks dead |

The `albatross-dead-forced-stalemate` test can be passed without knowing dead positions.

No test here depends on the right to castle. We have no game where that right decides whether a position is dead.
Earlier repetitions and the 50 and 75-move counts play no part in whether a position is dead.

Every `dead-near` test and every `birdie-few-pieces` test gives a series of moves that ends in checkmate in its
`about` line. The dead positions are proved by `tools/check_tests.py`, which searches every continuation. The
search stops a line when no checkmate can happen with the pieces left:

- bare kings;
- king and knight against king, settled by looking at every arrangement;
- bishops on squares of one color only. A mated king would stand on that color. Two of its neighbors of the other
  color, at right angles, cannot hold or be attacked by a bishop, and no king can cover both without touching it.

## New positions

Before we run an engine, we choose new Albatross positions of the same four kinds, so that stored answers do not
help. We publish them with the result.

    python3 tools/make_tests.py --new <seed> --out <folder>
    python3 tools/check_tests.py <folder>

The "seed" is any word or number. The same seed gives the same file, `albatross-new.txt`, with three positions of
each kind, for both colors. Different seeds give different positions. None of them is a published one. This takes
one to two minutes.

## What only complete games show

Some conditions cannot be shown by single positions. In complete games, we also check that the engine chooses its
own moves over a long game, that it moves all six kinds of pieces, that it plays both colors, that it castles on
both sides, makes a double step and captures en passant, and that it never makes an illegal move or gives a wrong
ruling.

## Length of the games

No test has more than 200 half-moves. The longest has 183. Length matters because an engine with a small history
buffer can fail a long game for a reason that has nothing to do with the condition under test. The tests of the
50 moves need more than 100 half-moves.

## When a test is added

New tests can be fairer to an engine that we tested earlier, or stricter. So whenever we add a test, or correct one, we go
back to the results that we already have before we use the new set:

1. **Engines that were held back.** Look for the condition in `tier.reasons` and `tier.missing` of every saved scorecard,
   and in our notes on engines without a scorecard. Any engine that stayed in a lower tier, stayed unplaced or became a
   Bogey because of it is tested again with the new set.
2. **Engines that passed.** An engine proven in the tier of the new test, or in a higher one, has to take the new test too.
   Until then, its result names the older set.
3. **Write it down.** The change that adds the test says which results we looked at and which engines have to be tested
   again, even if there are none.

The same goes for a mistake in the marker, a driver or the size counter that could have changed a result. We never change a
test so that a certain engine passes.

## Making and checking the files

    python3 tools/make_tests.py
    python3 tools/check_tests.py

Both need only the Python standard library. The generator is deterministic (the same code always writes the same
files) and takes two to three minutes. It builds most games with a search that looks for short ones. Some of its
games come from long searches, so it skips the attempts that are known to fail. The list is `FIRST` in
`make_tests.py`. If you change a search, remove its entry. The checker takes under a minute. It first counts move
trees of known size, to check its own move rules.

The tools and the marker (the program that tests engines) have separate move rules, so that each checks the other.
