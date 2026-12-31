# Safety record: Aybars_ChessAI

Source key: `git:https://github.com/cuneytinan/Aybars_ChessAI`
Saved copy: `github/cuneytinan__Aybars_ChessAI-9a9fb671a09e.tar.gz`
Commit: `9a9fb671a09ee78a476a5fd12b29f151da936618`
SHA-256 of the saved copy: `f3d64aadb42ed87a1005310eee23b389911496794b736a9196889425f61202a0`
This matches the checksum listed in `sources.json`.
Date: 2026-12-28

This record covers only the files that the commands in `aybars-chessai.engine` use. It was made by reading them. Nothing from the archive was built or run.

## Files read completely

| File | SHA-256 |
| --- | --- |
| `index.html` | `dd8960ae738e26766ee22bdd00d38a26a92fea28f23cf25bfd7c946bf2afc65f` |
| `black.html` | `e58940602fedd79d811d173c90544848203292664333c8e0503daa8ff9ce58f9` |

## Only searched

`README.md` was searched and `LICENSE` was glanced at. No page loads them. `README.md` links to outside web sites; those links are not part of the pages and were not followed.

## What was found

- Nothing is built. The two pages are opened in a browser.
- Each page is one long line with its style and script inside it. `black.html` differs from `index.html` in two places only: the engine's color (`D=8`) and the direction the board is drawn (`id=${w^7}`).
- The pages load nothing else: no outside scripts, styles, fonts, images, frames or trackers. The font named `_` is not fetched, so the browser uses a default.
- No network calls (`fetch`, `XMLHttpRequest`, `WebSocket`), no storage or cookies, no `eval` and no `Function` built from text. `setTimeout` is given a function.
- The script writes its own fixed text into the page with `innerHTML`. No outside input reaches it.
- The long string of letters is a table of piece and square values, read with `charCodeAt`. The starting position is made from a short string and a large number. Neither is run as code.
- The pages use `Math.random` and the clock, and set aside about 30 MB of tables.

## What the sealed setup still has to prevent

- Any network use. The browser is set offline and only local files are allowed, and the sandbox has no network.
- A local page reaching other local files: keep the browser inside the sandbox.
- The browser is normally started without its own sandbox, so the outer sandbox is the protection.
- Running out of memory or processor time: the web connection sets no memory limit for the browser, so keep the process and time limits and consider a limit on total memory.

Result: may run
