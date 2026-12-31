# Family checks

**The helper `check.py` is ready.** So are the keys `host`, `read-only` and `tool` (under `$CHESSGOLF_TOOLS`, shown as
`/tools/<name>`), in engine and family files, for `build.py`, the driver and `check.py`.

    cargo build --release
    python3 -I -B tests/families/check.py <driver> <engine file> [--dir <folder>] [--ro <folder>]... [--path <folder>]...

A stand-in engine file has `{how}` wherever the behaviour is chosen, such as `run = python3 -I stand-in.py {how}`.
It is replaced by `ok`, `illegal`, `wrong-ruling`, `silence`, `crash` and `flood`.
Its folder is copied, and its `build` lines run in the copy, inside the sandbox.

| `{how}` | After `e2e4` the stand-in |
| --- | --- |
| `ok` | moves `e7e5` |
| `illegal` | moves `a1a8` |
| `wrong-ruling` | prints a result that a `say.` line reads, and moves `e7e5` |
| `silence` | prints nothing and keeps running |
| `crash` | ends with a status other than 0 |
| `flood` | prints without end |

`--moves`, `--reply` and `--wrong` change the position and the two moves. With `color = white` the stand-in starts the
game and `ok` moves `e2e4`. With `needs = fen` the position is sent in place of the moves. For other `--moves`, give it with `--fen`. Without `{how}` the
engine file is a real engine: give its run folder from `build.py` with
`--dir`, and the checks that need a stand-in are left out.
