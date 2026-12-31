# Safety record: Tiny Dragon

Source key: `git:https://github.com/g-c-3/tiny-dragon`
Saved copy: `github/g-c-3__tiny-dragon-fd8d1615b600.tar.gz`
SHA-256 of the saved copy: `2b9135d5658c4ee5ba7472bb0342155f7420a0a0b93338947b3824c68af6c7ef`
Date: 2026-12-30

Read in full before anything was built: `tiny.asm`, `README.md`, `index.html`, `.github/workflows/cleanup-runs.yml`;
`tiny.com` was looked at as bytes and not run.
`tiny.asm` uses int 10h (screen mode), int 16h (keys) and the text screen at B800h. No include, incbin, file,
port, network or process use. Not used and not copied into the build: `index.html` (it loads js-dos from the
internet), the workflow (it deletes old runs of the author's repository), `tiny.com`.

Result: may run
