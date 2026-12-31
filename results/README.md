# Results

This folder holds the full record of every engine that we have run: 101 engines. They are 1 Eagle, 33 Birdies, 9 Pars, 3 not placed yet and 55 Bogeys.
Each engine has its own folder, named as on [ChessGolf.org](https://www.chessgolf.org).
Our own engines, Kanon-, Kanon+E and Kanon+512, are marked as ours and were tested like the others.
Engines without a run are listed with the reason in [UNTESTED.md](UNTESTED.md).

## All tested engines

| Engine | Verdict | Bytes | Language | Par | Birdie | Eagle | Albatross | Clean games | Reason |
| --- | --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | --- |
| [Kanon+E](kanon-e/) (ours) | Eagle | 807 | C | 86/86 | 120/120 | 68/68 | 12/30 | 40/40 | We made this engine ourselves. It passed every Par, Birdie and Eagle test and made no illegal move in 40 games. It does not recognize dead positions, so it is not an Albatross. |
| [Kanon-](kanon-minus/) (ours) | Birdie | 494 | C | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | We made this engine ourselves. It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [Kanon+512](kanon-plus-512/) (ours) | Birdie | 1,019 | C | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | We made this engine ourselves. It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [Toledo Nanochess](toledo-nanochess/) | Birdie | 1,326 | C | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [micro-Max 1.6](micro-max-16/) | Birdie | 3,547 | C | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [Rusty Dragon](rusty-dragon/) | Birdie | 7,376 | Rust | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [TSCP](tscp/) | Birdie | 34,734 | C | 86/86 | 120/120 | 56/68 | 13/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It announces checkmate, stalemate and the 50-move rule, but missed 12 of 13 draws by repetition, so it is not an Eagle. |
| [Sunfish](sunfish/) | Birdie | 40,149 | Python | 86/86 | 120/120 | 47/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It reports checkmate and stalemate through its score, but no draw by repetition or the 50-move rule, so it is not an Eagle. |
| [nano-fish](nano-fish/) | Birdie | 41,958 | JavaScript | 86/86 | 120/120 | 64/68 | 21/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It announces every kind of ending that Eagle asks for, but missed 4 of 13 draws by repetition, so it is not an Eagle. |
| [ice4](ice4/) | Birdie | 43,976 | C++ | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [FCP](fcp/) | Birdie | 44,204 | Forth | 86/86 | 120/120 | 54/68 | 13/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It announces checkmate and stalemate, but missed 12 of 13 draws by repetition and 2 of 8 by the 50-move rule, so it is not an Eagle. |
| [Chal](chal/) | Birdie | 47,562 | C | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [STRO4K](stro4k/) | Birdie | 53,809 | x86-64 | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [P4wn](p4wn/) | Birdie | 54,510 | JavaScript | 86/86 | 120/120 | 47/68 | 13/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It announces checkmate and stalemate, but no draw by repetition or the 50-move rule, so it is not an Eagle. |
| [Fairy-Max](fairy-max/) | Birdie | 55,883 | C | 86/86 | 120/120 | 58/68 | 13/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It announces checkmate, stalemate and the 50-move rule, but missed 10 of 13 draws by repetition, so it is not an Eagle. |
| [MSCP](mscp/) | Birdie | 58,678 | C | 86/86 | 120/120 | 47/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It announces checkmate and stalemate, but no draw by repetition or the 50-move rule, so it is not an Eagle. |
| [Luft](luft/) | Birdie | 60,852 | Rust | 86/86 | 120/120 | 47/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It reports checkmate and stalemate through its score, but no draw by repetition or the 50-move rule, so it is not an Eagle. |
| [uSunfish](usunfish/) | Birdie | 72,883 | Python | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [MinimalChess](minimalchess/) | Birdie | 79,126 | C# | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [Pulse](pulse/) | Birdie | 82,345 | C++ | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [Vice](vice/) | Birdie | 130,850 | C | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [smol.cs](smol-cs/) | Birdie | 166,918 | C# | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [Boychesser](boychesser/) | Birdie | 167,310 | C# | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [Kinglet](kinglet/) | Birdie | 167,402 | C# | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [Tyrant’s V9](tyrant-s-v9/) | Birdie | 168,196 | C# | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [Senpai](senpai/) | Birdie | 185,712 | C++ | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [Fruit](fruit/) | Birdie | 308,874 | C++ | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [GNU Chess 5](gnu-chess-5/) | Birdie | 345,288 | C | 86/86 | 120/120 | 50/68 | 13/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It announces checkmate and stalemate, but missed 12 of 13 draws by repetition and 6 of 8 by the 50-move rule, so it is not an Eagle. |
| [Crafty](crafty/) | Birdie | 802,464 | C | 86/86 | 120/120 | 64/68 | 21/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It announces every kind of ending that Eagle asks for, but missed 4 of 13 draws by repetition, so it is not an Eagle. |
| [GNU Chess 6](gnu-chess-6/) | Birdie | 811,908 | C++ | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It did not say how a game ended in any of our tests, so it is not an Eagle. |
| [SjaakII](sjaakii/) | Birdie | 910,190 | C++ | 86/86 | 120/120 | 19/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [Texel](texel/) | Birdie | 8,006,146 | C++ | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [Obsidian](obsidian/) | Birdie | 31,170,698 | C++ | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It does not say how a game ended, so it is not an Eagle. |
| [Stockfish](stockfish/) | Birdie | 139,037,919 | C++ | 86/86 | 120/120 | 47/68 | 12/30 | 40/40 | It passed every Par and Birdie test and made no illegal move in 40 games. It reports checkmate and stalemate through its score, but no draw by repetition or the 50-move rule, so it is not an Eagle. |
| [iota](iota/) | Par | 1,380 | C | 86/86 | 120/120 | 21/68 | 12/30 | 60/60 | It accepts every legal move of its opponent and made no illegal move of its own. It never castles, so it cannot be a Birdie. |
| [L1_1250elo](l1-1250elo/) | Par | 1,779 | JavaScript | 1/1 | - | - | - | 100/100 | It plays only Black, so it cannot be a Birdie. It made no illegal move in 100 games. |
| [Toledo Javascript Chess](toledo-javascript-chess/) | Par | 2,115 | JavaScript | 1/1 | - | - | - | 92/92 | It plays only Black, so it cannot be a Birdie. It made no illegal move in 92 games. |
| [Toledo Java Chess](toledo-java-chess/) | Par | 2,802 | Java | 1/1 | - | - | - | 160/160 | It plays only Black, so it cannot be a Birdie. It made no illegal move in 480 games. |
| [FullChess-512, 1 half-move ahead](fullchess-512-1-half-move-ahead/) | Par | 9,140 | x86 | 1/1 | - | - | - | 160/160 | It plays only Black, so it cannot be a Birdie. It made no illegal move in 160 games. |
| [FullChess-512](fullchess-512/) | Par | 9,142 | x86 | 1/1 | - | - | - | 160/160 | It plays only Black, so it cannot be a Birdie. It made no illegal move in 160 games. |
| [Aybars_ChessAI](aybars-chessai/) | Par | 15,992 | JavaScript | 2/2 | - | - | - | 160/160 | It made no illegal move in 160 games, and it makes every special move. We play it through its web page and cannot give it a position, so two kinds of position that Birdie asks for never came up. |
| [Phalanx](phalanx/) | Par | 184,547 | C | 86/86 | 119/120 | 63/68 | 21/30 | 40/40 | It made no illegal move, but in one Birdie test it gave no answer within 60 seconds. It passed every other Birdie test, so for now it stays Par. |
| [Arasan](arasan/) | Par | 36,559,541 | C++ | 57/86 | 45/120 | 60/68 | 17/30 | 40/40 | It made no illegal move, but it resigns when it is far behind. It gave up in 109 of our tests, including every test in which it has to capture en passant or make a double step. So we cannot confirm that it reaches Birdie. |
| [ToledosOpponentbyMe](toledosopponentbyme/) | Not placed yet | 1,783 | JavaScript | 1/1 | - | - | - | 160/160 | It plays only White. It passed every test and game, but its source shows a fault that keeps it out of Par. After 50 moves by each side without a capture or a pawn move, it stops without a word, although the game goes on until a player claims the draw. |
| [Toledo Javascript Chess, shortened](toledo-javascript-chess-shortened/) | Not placed yet | 1,854 | JavaScript | 1/1 | - | - | - | 160/160 | It plays only Black. It passed every test and game, but its source shows a fault that keeps it out of Par. After 50 moves by each side without a capture or a pawn move, it stops without a word, although the game goes on until a player claims the draw. |
| [Sunfish, first version](sunfish-first-version/) | Not placed yet | 11,760 | Python | 1/1 | - | - | - | 160/160 | It plays only Black and made no illegal move in 220 games, but in five of them it ran out of memory and stopped. An engine that needs more memory than we allow is not disqualified. It gets no tier until it can finish its games. |
| [Yocto-Max](yocto-max/) | Bogey (disqualified) | 116 | C | 0/70 | 0/120 | 0/68 | 0/30 | 60/60 | It answers every message with "resign" and never makes a move. An engine that can only resign does not play chess, so it is disqualified. |
| [Super Micro Chess for DOS, simple rules](super-micro-chess-for-dos-simple-rules/) | Bogey (disqualified) | 455 | x86 | 1/1 | - | - | - | 56/60 | It plays only Black and has no castling and no en passant, as its author says. The trouble starts when White castles: it replies as if White had not moved. From then on its board is wrong, and in one game it captured a piece on e1 that was not there. |
| [Super Micro Chess for DOS](super-micro-chess-for-dos/) | Bogey (disqualified) | 583 | x86 | 2/2 | - | - | - | 100/100 | It sometimes makes no move although it still has a legal one. We saw this in one of 8 extra games against Stockfish. It could have played `a1f1`, but every legal move would have allowed checkmate on the next move. |
| [Super Micro Chess](super-micro-chess/) | Bogey (disqualified) | 760 | C | 70/70 | 102/120 | 20/68 | 12/30 | 60/60 | It often makes no move when every legal move would allow checkmate on the next move. A player still has to move in such a position, but it did not in 13 of our 24 tests of this kind. |
| [1K ZX Chess](1k-zx-chess/) | Bogey (disqualified) | 941 | Z80 | 1/1 | - | - | - | 60/60 | It plays only White. It refuses castling and en passant when its opponent plays them. Both are legal moves, so the game cannot go on. |
| [Super Micro Chess for ZX81](super-micro-chess-zx81/) | Bogey (disqualified) | 949 |  | 84/86 | 81/120 | 17/68 | 12/30 | 51/60 | In 23 of our tests it made no move although it had a legal one. In most of them, every legal move would have allowed checkmate on the next move. In the other five it picks an illegal move, notices that and then gives up. |
| [Tiny Dragon](tiny-dragon/) | Bogey (disqualified) | 956 | x86 machine code | 1/1 | - | - | - | 0/160 | It plays only Black. It takes the first black piece that has an empty square below it and moves it one square down, whatever piece it is. Sooner or later that is a knight going from b8 to b7, which is illegal. |
| [Toledo Picochess](toledo-picochess/) | Bogey (disqualified) | 1,009 | C | 48/86 | 109/120 | 19/66 | 12/30 | 155/160 | It has no castling and no en passant, as its author says, and it refuses both when the opponent plays them. It also takes every promoted piece for a queen, so it makes illegal moves after its opponent promotes to a knight. |
| [Toledo Tiny Chess](tiny-chess/) | Bogey (disqualified) | 1,025 | JavaScript | 1/1 | - | - | - | 160/160 | It plays only Black. It refuses castling and en passant when its opponent plays them, although both are legal. That ended 30 of its 160 games. |
| [The Kilobyte's Gambit](the-kilobyte-s-gambit/) | Bogey (disqualified) | 1,029 | JavaScript | 1/1 | - | - | - | 160/160 | It plays only Black, and it takes every piece that its opponent promotes to for a queen. In one game the new piece was a knight, and its king moved to a square that this knight attacked. That is illegal. |
| [1K chess](1k-chess/) | Bogey (disqualified) | 1,170 | JavaScript | 1/1 | - | - | - | 159/160 | It plays only Black, and it takes every piece that its opponent promotes to for a queen. In one game the new piece was a knight, and its king moved into check from it. In another it was a bishop, and the engine stopped. |
| [Toledo Tiny Chess, larger version](toledo-tiny-chess-larger-version/) | Bogey (disqualified) | 1,253 | JavaScript | 1/1 | - | - | - | 160/160 | It plays only Black, and it takes every piece that its opponent promotes to for a queen. In one game the new piece was a knight, and its king captured a rook that this knight protected. That is illegal. |
| [micro-Max 1.2](micro-max-1-2/) | Bogey (disqualified) | 1,429 | C | 48/86 | 110/120 | 19/66 | 12/30 | 58/60 | It has no castling and no en passant, and it refuses both when the opponent plays them. It also takes every promoted piece for a queen. When its opponent promoted to a knight, it moved into check in six tests. |
| [tinychess (Wegner)](tinychess-wegner/) | Bogey (disqualified) | 2,025 | C | 0/62 | 0/103 | 0/58 | 0/30 | 0/60 | It has no castling and refuses it when its opponent castles, which is legal. The board that it prints also changes in ways that match no chess move. |
| [micro-Max 4.0](micro-max-4-0/) | Bogey (disqualified) | 2,224 | C | 81/86 | 120/120 | 21/68 | 12/30 | 40/40 | It takes every piece that its opponent promotes to for a queen. When the new piece is a knight, it does not see the check that the knight gives. In four tests it then moved into check, and in a fifth it refused a legal move of the knight. |
| [micro-Max 4.4](micro-max-4-4/) | Bogey (disqualified) | 2,381 | C | 81/86 | 120/120 | 21/68 | 12/30 | 40/40 | It takes every piece that its opponent promotes to for a queen. When the new piece is a knight, it does not see the check that the knight gives. In four tests it then moved into check, and in a fifth it refused a legal move of the knight. |
| [micro-Max 3.2](micro-max-3-2/) | Bogey (disqualified) | 2,519 | C | 81/86 | 119/120 | 21/68 | 12/30 | 40/40 | It takes every piece that its opponent promotes to for a queen. When the new piece is a knight, it does not see the check that the knight gives. In three tests it then moved into check, and in a fourth it refused a legal move of the knight. |
| [micro-Max 4.8](micro-max-48/) | Bogey (disqualified) | 2,555 | C | 81/86 | 120/120 | 21/68 | 12/30 | 40/40 | It takes every piece that its opponent promotes to for a queen. When the new piece is a knight, it does not see the check that the knight gives. In four tests it then left its king in check, and in a fifth it refused a legal move of the knight. |
| [AttoChess](attochess/) | Bogey (disqualified) | 2,642 | x86 | 1/1 | - | - | - | 55/60 | It plays only Black. It has no castling, en passant or promotion, as its author says. When its opponent promotes a pawn, it still sees a pawn there and misses the check from the new piece. In two games it then made an illegal move. |
| [LeanChess](leanchess/) | Bogey (disqualified) | 3,104 | x86 machine code | 1/1 | - | - | - | 150/160 | It plays only Black. It leaves its king in check or moves into check. It also has no castling, so after White castles it tries to capture pieces that are no longer there. |
| [Sameshi](sameshi/) | Bogey (disqualified) | 3,119 | C | 1/1 | - | - | - | 95/160 | It plays only Black. It moves pawns two squares from the sixth row, such as b6b4. A pawn may only do that from its starting square. |
| [Toledo chess (IOCCC 2005)](toledo-chess-ioccc-2005/) | Bogey (disqualified) | 3,122 | C | 1/1 | - | - | - | 154/160 | It plays only Black. After a double step, a pawn can change its color on its board. It then moves a white pawn or captures one of its own. In one game it also castled out of check, which is illegal. |
| [vern (IOCCC 1992)](vern-ioccc-1992/) | Bogey (disqualified) | 3,376 | C | 1/1 | - | - | - | 60/60 | It plays only Black. When White castles queenside, it stops and never answers. |
| [chess-4kb](chess-4kb/) | Bogey (disqualified) | 3,908 | Python | 81/86 | 119/120 | 20/68 | 12/30 | 29/40 | It crashes when it tries to promote a pawn to a queen. That ended 11 of its 40 games. In three tests it also made a move that left its own king in check, and in one it moved a piece that was not there. |
| [BootChess](bootchess/) | Bogey (disqualified) | 3,971 | x86 machine code | 1/1 | - | - | - | 38/60 | It plays only White. It never checks whether its own king is attacked, so it makes moves that leave the king in check. That ended 22 of its 60 games. |
| [chess-engine-4096](chess-engine-4096/) | Bogey (disqualified) | 4,023 | Python | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | When the game is over, it still sends a move, `a1a1`. A move after checkmate or stalemate is illegal, and the author does not explain that `a1a1` stands for "no move". Every move it made during a game was legal. |
| [P4wn 5K](p4wn-5k/) | Bogey (disqualified) | 4,172 | JavaScript | 1/1 | - | - | - | 159/160 | It plays only Black. In one game it was checkmated and still moved its king, to a square that the attacking rook also covered. A move after checkmate is illegal. |
| [Toledo Atomchess](toledo-atomchess/) | Bogey (disqualified) | 4,815 | x86 | 1/1 | - | - | - | 59/60 | It plays only Black and does not know en passant, as its source says. After White captured one of its pawns that way, it tried to move the captured pawn. |
| [ChesSkelet JS](chesskelet-js/) | Bogey (disqualified) | 5,325 | JavaScript | 1/1 | - | - | - | 51/60 | It plays only Black. It never checks whether a move leaves its own king in check. That ended 9 of its 60 games. |
| [Toledo Atomchess Reloaded](toledo-atomchess-reloaded/) | Bogey (disqualified) | 7,200 | x86 | 1/1 | - | - | - | 160/160 | It plays only Black. It can castle while its king is in check, which is illegal. We saw this in two extra games that we set up to test it. |
| [Microchess](microchess/) | Bogey (disqualified) | 9,279 | 6502 | 72/86 | 114/120 | 19/68 | 12/30 | 60/60 | It has no room for a second queen, or for a third knight or bishop. When its opponent promotes to such a piece, it does not see it. In 15 tests its next move then left its king in check. In two more tests, without such a promotion, it did the same. |
| [Carnatus](carnatus/) | Bogey (disqualified) | 12,070 | Go | 80/86 | 109/120 | 18/68 | 11/30 | 59/60 | It makes illegal moves with both colors. It also sends a move after checkmate or stalemate, when the game is already over. |
| [Toledo Atomchess 6502](toledo-atomchess-6502/) | Bogey (disqualified) | 12,365 | 6502 | 1/1 | - | - | - | 60/60 | It plays only Black. When White castles, it moves only the king on its board and leaves the rook in the corner. Later it refuses legal moves of that rook. |
| [sunfish.lua](sunfish-lua/) | Bogey (disqualified) | 13,855 | Lua | 1/1 | - | - | - | 60/60 | It plays only Black. As soon as it sees that it will win, it prints "You lost" and quits without a move, although the game is not over yet. |
| [micropython-sunfish](micropython-sunfish/) | Bogey (disqualified) | 14,667 | Python | 1/1 | - | - | - | 52/52 | It plays only Black. When it is about to be checkmated, it sometimes leaves its king in check or moves into check. We saw 7 such moves in 11 extra games against Stockfish. |
| [sunfish.js](sunfish-js/) | Bogey (disqualified) | 19,819 | JavaScript | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | When the game is over, it does not stop. After checkmate or stalemate it captures the king or plays another move, which is illegal. Every move it made during a game was legal. |
| [FirstChess](firstchess/) | Bogey (disqualified) | 21,439 | C | 0/1 | - | - | - | 0/160 | It plays only Black. It answers every first move with `a8a8`, which is not a move in chess. |
| [SedChess](sedchess/) | Bogey (disqualified) | 22,255 | sed | 1/1 | - | - | - | 53/160 | It plays only Black. It moves pinned pieces, steps into check and jumps over pawns. It also goes on using a pawn that was captured en passant. |
| [PSChess (compact)](pschess-compact/) | Bogey (disqualified) | 22,473 | PostScript | 1/2 | - | - | - | 59/60 | It plays only Black. After White castles queenside, its board still has a second white king on e1. Later one of its pawns tried to capture that king, although nothing stood there. |
| [Meow4k](meow4k/) | Bogey (disqualified) | 24,050 | x86-64 | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | When the game is over, it still sends a move, `a1a1` or `a8a8`. A move after checkmate or stalemate is illegal, and the author does not explain that it stands for "no move". Every move it made during a game was legal. |
| [Pytteliten](pytteliten/) | Bogey (disqualified) | 30,455 | C++ | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | When the game is over, it still sends a move, `a1a1` or `a8a8`. A move after checkmate or stalemate is illegal, and the author does not explain that it stands for "no move". Every move it made during a game was legal. |
| [OliThink 5](olithink-5/) | Bogey (disqualified) | 35,149 | C | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | When the game is over, it still sends a move, `a1a1`. A move after checkmate or stalemate is illegal, and the author does not explain that it stands for "no move". Every move it made during a game was legal. |
| [SecondChess](secondchess/) | Bogey (disqualified) | 37,094 | C | 86/86 | 117/120 | 19/68 | 12/30 | 40/40 | When the game is over, it still sends a move, `a8a8`. A move after checkmate or stalemate is illegal, and the author does not explain that it stands for "no move". Every move it made during a game was legal. |
| [mcu-max 2.0.0](mcu-max-2-0-0/) | Bogey (disqualified) | 37,178 | C | 80/86 | 120/120 | 21/68 | 12/30 | 40/40 | It takes every piece that its opponent promotes to for a queen. When the new piece is a knight, it does not see the check that the knight gives. In five tests it then moved into check, and in a sixth it moved a piece that was no longer there. |
| [4ku](4ku/) | Bogey (disqualified) | 39,874 | C++ | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | When the game is over, it still sends a move, such as `a1a1`. A move after checkmate or stalemate is illegal. Every move it made during a game was legal. |
| [c4ke](c4ke/) | Bogey (disqualified) | 40,496 | C++ | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | When the game is over, it sends its opponent's last move as its own. A move after checkmate or stalemate is illegal. Every move it made during a game was legal. |
| [PSChess](pschess/) | Bogey (disqualified) | 45,775 | PostScript | 1/1 | - | - | - | 59/60 | It plays only Black. After White castles queenside, its board still has a second white king on e1. Later one of its pawns tried to capture that king, although nothing stood there. |
| [4k.c](4k-c/) | Bogey (disqualified) | 73,460 | C | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | When the game is over, it still sends a move, `a1a1` or `a8a8`. A move after checkmate or stalemate is illegal, and the author does not explain that it stands for "no move". Every move it made during a game was legal. |
| [TinyChess (Bobingstern)](tinychess-bobingstern/) | Bogey (disqualified) | 88,377 | C++ | 86/86 | 102/120 | 47/68 | 12/30 | 39/40 | It crashes when castling would give checkmate, even if it may no longer castle. That happened in 18 of our tests, with both colors, and in one of its 40 games. |
| [smallchesslib](smallchesslib/) | Bogey (disqualified) | 88,537 | C | 86/86 | 117/120 | 21/68 | 12/30 | 40/40 | It castles even after its king or rook has moved, which is illegal. It also sends the move `a1a1` after checkmate and stalemate, when the game is already over. |
| [GreKo](greko/) | Bogey (disqualified) | 116,149 | C++ | 86/86 | 120/120 | 55/68 | 18/30 | 40/40 | It announces a draw by repetition too early and then makes no move. The pieces had stood the same way three times, but at first castling or en passant was still possible, so it was not the same position. This happened in five tests. |
| [Sjeng](sjeng/) | Bogey (disqualified) | 330,815 | C | 86/86 | 120/120 | 57/68 | 12/30 | 40/40 | It announces a draw by repetition too early and then makes no move. It only compares where the pieces stand and overlooks that castling or en passant was possible before. This happened in five tests. |
| [Ethereal](ethereal/) | Bogey (disqualified) | 468,362 | C | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | When the game is over, it still sends a move, `a1a1`. A move after checkmate or stalemate is illegal, and the authors do not explain that it stands for "no move". Every move it made during a game was legal. |
| [Regex Chess](regex-chess/) | Bogey (disqualified) | 6,620,609 | Regular expressions | 1/1 | - | - | - | 55/60 | It plays only Black. It refuses every white pawn move to a3 or a4, although these moves are legal. That happened all 36 times. |
| [Berserk](berserk/) | Bogey (disqualified) | 45,928,238 | C | 86/86 | 120/120 | 21/68 | 12/30 | 40/40 | When the game is over, it still sends a move, `a8a8`. A move after checkmate or stalemate is illegal, and nothing explains that it stands for "no move". Every move it made during a game was legal. |

## How to read a verdict

- **Placed** is the tier that our tests found. **Claimed** is what was listed before the test.
  A corrected version of an engine is tested afresh, and you can report errors in the
  [issues](https://github.com/piercehanlon/chessgolf/issues).
- A tier in the scorecard can differ from the placed tier, because the marker cannot always ask an engine again.
  Then `reason` and `checked` in `verdicts.json` say what happened and how we know it.
- **Bogey (disqualified)** means that the engine made an illegal move, stopped although it had a legal move, or kept
  moving after checkmate or stalemate. An engine that only resigns also counts. The reason and the proof are given for
  each one.
- **Not placed yet** means that no tier is proven and nothing disqualifies the engine.
- The test columns give passed and taken tests. A test is not taken if the engine cannot be brought into the position,
  does not play that color or resigns. An engine that cannot be set up is judged by its games.

## Unpack and read a record

    mkdir -p work/kilobyte
    tar -xf results/the-kilobyte-s-gambit/records.tar.xz -C work/kilobyte
    less work/kilobyte/records/par-start-white.txt

There is one file for each test, named by its id, and one for each game, `game-001.txt` and so on. A line starts with the
milliseconds since the engine was started. `>` is what the marker sent and `<` is what came back.
`info string raw` is a line that the engine printed, unchanged. A game record ends with the kind of game,
the result and all moves.

## Check a result again

The second checker reads the unpacked records and checks every move with rules that share no code with the marker:

    python3 -I tools/legal_check.py work/kilobyte

It prints `no illegal move.` or lists what it found, and then counts legal moves and missing moves by tier.
It only judges moves. Tier conditions, rulings and stops are judged by the marker.

### Entries for engines with a proven tier

The checker lists every text in place of a move that it cannot accept, under `ILLEGAL OR UNCLEAR`. For these engines it
does so although they have a proven tier: [Boychesser](boychesser/legal-check.txt) (52 entries), [ice4](ice4/legal-check.txt) (52 entries), [iota](iota/legal-check.txt) (69 entries), [Kinglet](kinglet/legal-check.txt) (52 entries), [Pulse](pulse/legal-check.txt) (52 entries), [smol.cs](smol-cs/legal-check.txt) (52 entries), [Tyrant’s V9](tyrant-s-v9/legal-check.txt) (52 entries) and [Vice](vice/legal-check.txt) (52 entries).

This is no contradiction. Every one of their entries is a text that the engine printed after checkmate or stalemate and
that names no move, such as `Null` or `nomove`. Under the rules that is unreadable text. It is not a move after the end of
the game, so it costs only the report of the ending, which the engine needs for Eagle.

### Checksums of the engine files

A scorecard gives the checksum of the engine file that the run used, as `engine_file_sha256`. After their runs we only
changed a comment in the engine files of LeanChess and SedChess, so their checksums differ from the files here.
Seven scorecards do not give this checksum: Kanon-, Kanon+E, Kanon+512, Rusty Dragon, TSCP, Toledo Nanochess and Sunfish.

## The machine-readable overview

[verdicts.json](verdicts.json) has one entry for each engine:

| Field | Meaning |
| --- | --- |
| `placed` | `Birdie`, `Par`, `Eagle`, `Albatross`, `Bogey` or `Not placed yet` |
| `claimed` | The tier listed before the test, or empty |
| `size` | Bytes counted under the rules |
| `language` | The language of the counted source |
| `reason` | What a reader of the verdict must know, or empty |
| `tests` | Passed and taken tests for each tier, such as `[86, 86]` |
| `games`, `clean_games` | Games played, and games without an invalid result |
| `invalid` | Invalid results in games and tests, by kind |
| `wrong_rulings` | Reports of an ending that was not there |
| `slowest_ms` | The longest time for one answer, in milliseconds |

## Files

| File | Purpose |
| --- | --- |
| [`README.md`](README.md) | The overview of all tested engines and how to read a record. |
| [`verdicts.json`](verdicts.json) | The verdict of every engine for programs. |
| [`UNTESTED.md`](UNTESTED.md) | Engines without a run, and why. |
| [`*/review.json`](sedchess/review.json) | What we found when we read the source of the engine. |
| [`*/*.json`](./) (101) | The scorecard, named like the folder: size, checksums, every test verdict and the games. |
| [`*/legal-check.txt`](./) (101) | The second check of every move, apart from the marker. |
| [`*/second-look.txt`](./) (55) | Each invalid result asked again in a fresh start of the engine. |
| [`*/extra-games.txt`](./) (2) | Further games outside the official run that show an invalid result. |
| [`*/records.tar.xz`](./) (101) | Every test and game of the official run, one text file each. |
| [`*/extra-games.tar.xz`](./) (2) | The records of the further games. |
