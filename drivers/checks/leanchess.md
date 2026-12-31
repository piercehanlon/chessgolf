# Safety record: LeanChess

Source key: `git:https://github.com/leanchess/leanchess`
Saved copy: `github/leanchess__leanchess-3d0e2f156993.tar.gz`
SHA-256 of the saved copy: `0644cd8d5f926d9ce06435b9d3538ee9b66afd55368cd5f33ff665f94811e756`
Date: 2026-12-30

Read in full before anything was built: `LC.ASM`, `README.md`; `LICENSE` is MIT. The archive holds nothing else.
`LC.ASM` uses int 10h (screen mode) and int 21h AH=01h and AH=09h only. No include, incbin, file, port,
network or process use, no hidden payload. No program from the download is used.

Result: may run
