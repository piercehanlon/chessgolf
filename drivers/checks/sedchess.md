# Safety record: SedChess

Source key: `git:https://github.com/bolknote/SedChess`
Saved copy: `github/bolknote__SedChess-b6923adc627c.tar.gz`
Commit: `b6923adc627c4543bd3d8d52f68452034f644640`
SHA-256 of the saved copy: `73be2073271189be841bb138ae537da4b7e4334db952f11ee9bd089a8930dc80`
This matches the checksum listed in `sources.json`.
Date: 2026-12-28

This record covers only the files that the commands in `sedchess.engine` use. It was made by reading them. Nothing from the archive was built or run.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `chess.sed` | `08b3410935c6c7ec098f984b904f6cf8665eee951d28e41653fa70e4062c35bd` |

## Only searched

`README.md` was also read. The other file, `.gitignore`, holds one line naming `chess.log`. The run command uses neither.

## What was found

- Run command: `sed -u -f chess.sed`. Nothing is built.
- All commands in the script were also listed with a small parser. There is no `e` command, no `e` or `w` option on any `s` command, and no `r`, `R` or `W` command.
- There is one `w` command: on line 488, for the file `chess.log`. GNU sed creates that file, or empties it, in the working folder each time the script starts. The line that would write to it belongs to a debugging step (lines 485 to 490) that the program never asks for: its task list comes from the text on lines 1 to 199, which does not call it, and lines 204 to 220 accept only a move or `q` from the player and discard other input.
- No network use, no other programs started, no environment variables.
- The only control sequences in the file move the cursor, clear the screen and set colors.
- Moves typed by the player are checked for shape, not for being legal.
- Because of the `w` command, the `--sandbox` option of GNU sed would refuse to load this script.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- The file `chess.log`: the engine's folder has to be writable, and must not hold a link with that name that points elsewhere. The saved archive holds no links.
- Running on without end: keep the time limit.

Result: may run
