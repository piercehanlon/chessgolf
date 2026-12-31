# Rules

The rules, version 1.1, as locked. Every result names the version that it was tested with. A changed rule gets a new
version number. Only the number of test positions is updated when tests are added.

The same text is on [ChessGolf.org](https://www.chessgolf.org/#rules). `SHA256SUMS` holds the checksums:

    cd rules/1.1 && sha256sum -c SHA256SUMS

## Files

| File | Purpose |
| --- | --- |
| [`README.md`](README.md) | What the locked rules are and how to check them. |
| [`*/rules.md`](1.1/rules.md) | The rules. |
| [`*/terms.md`](1.1/terms.md) | The terms that the rules use. |
| [`*/SHA256SUMS`](1.1/SHA256SUMS) | Checksums of both. |
