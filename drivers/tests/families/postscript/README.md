# PostScript stand-in

`stand-in.ps` knows no chess. It shows that a second PostScript program works with `families/postscript.family`
and its own engine file, and that a right move, a wrong move, a wrong result, silence, a crash and endless output
reach the marker unchanged.

    python3 -I -B tests/families/check.py <driver> tests/families/postscript/postscript-stand-in.engine
