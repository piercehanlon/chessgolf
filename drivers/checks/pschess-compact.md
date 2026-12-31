# Safety record: PSChess, compact version

Source key: `git:https://github.com/nst/PSChess`
Saved copy: `github/nst__PSChess-8d06b34c7cad.tar.gz`
Commit: `8d06b34c7cadf2a5856d1e54072560a971159b3e`
SHA-256 of the saved copy: `99a354acfcec7f12c9a9faa1a9a1a0217fe874be9a79f71e391aa8ef28fd700d`
This matches the checksum listed in `sources.json`.
Date: 2026-12-29

This record covers only the file that `pschess-compact.engine` uses. It was made by reading it. It was not run before.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `pschess_compact.ps` | `eea447b8fdbb966a0f6b7db0d1113fd82629997f56161b10723ca26c66957313` |

## Not used

The other version (`main.ps` and the three files it runs) has its own record, `pschess.md`.

## What was found

- One file. It runs no other file: there is no `run`, `deletefile`, `renamefile`, `filenameforall` or `%pipe%`.
- The only file operation is reading typed lines from `%lineedit`. The words typed are split with `token` and only
  compared as text. They are not run.
- `exec` runs only the drawing procedures that the file itself defines for the piece letters. `findfont` loads a font
  that Ghostscript ships. `quit` ends the interpreter.
- Output goes to standard output and to the page. No network use and no other programs.

## What the sealed setup still has to prevent

- Any network use.
- Reading the home folder or any file outside the engine's folder and the read-only system folders.
- Writing anywhere except the engine's folder and a private temporary folder.
- Running on without end: keep the time limit.

Result: may run
