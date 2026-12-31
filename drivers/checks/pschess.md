# Safety record: PSChess

Source key: `git:https://github.com/nst/PSChess`
Saved copy: `github/nst__PSChess-8d06b34c7cad.tar.gz`
Commit: `8d06b34c7cadf2a5856d1e54072560a971159b3e`
SHA-256 of the saved copy: `99a354acfcec7f12c9a9faa1a9a1a0217fe874be9a79f71e391aa8ef28fd700d`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

This record covers only the files that `pschess.engine` uses. It was made by reading them. Nothing from the archive was built or run before it.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `main.ps` | `d0e9d84bd20c96cb39c12056ce456db01f1f294c8898b591530876ce0a9fa532` |
| `drawing.ps` | `d51063bd648442f1f5d55a650ce4885c678521671d913426cc31b67b0dd0d263` |
| `logic_chess.ps` | `13c3459da66f1f57d6302b35a2f63f6b257369bb85551bbf14f9cef0cde03bf7` |
| `logic_board.ps` | `d9b81537795c0fb70360f269d394b2931cd26985efac0f936aaba455d8ea05a9` |

## Not used

`pschess_compact.ps` is a separate, one-file version and was read for comparison. `tests_logic.ps`, `tests_visual.ps`,
`pschess.png` and `LICENSE` are not used. `README.md` was read.

## What was found

- The author's command is `gs -DNOSAFER main.ps`. It is used as it is, so Ghostscript's own file protection is off and
  only the sandbox protects the computer.
- `main.ps` runs `drawing.ps`, which runs `logic_chess.ps`, which runs `logic_board.ps`. These are the only files read
  by name. There is no `deletefile`, `renamefile`, `filenameforall` or `%pipe%`, and no file is opened for writing.
- The only other file operation is reading typed lines from `%lineedit`. The words typed are split with `token` and
  only compared as text. They are not run.
- `exec` runs only the drawing procedures that `drawing.ps` itself defines for the piece letters. `setpagedevice` sets
  a page size. `findfont` loads a font that Ghostscript ships.
- Output goes to standard output and to the page. `quit` ends the interpreter.
- No network use and no other programs.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder and the read-only system folders. With the file
  protection off, this is left to the sandbox alone.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on without end: keep the time limit.

Result: may run
