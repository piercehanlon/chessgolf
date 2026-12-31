# Forth stand-in

`stand-in.fs` knows no chess. It shows that a second Forth program works with `families/forth.family` and its own engine
file, and that a right move, a wrong move, a wrong result, silence, a crash and endless output reach the marker
unchanged. It needs Gforth 0.7.3 in the folder `gforth` under `$CHESSGOLF_TOOLS`.

    python3 -I -B tests/families/check.py <driver> tests/families/forth/forth-stand-in.engine
