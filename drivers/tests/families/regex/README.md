# Regular expression stand-in

`stand-in.py` applies the replacements in `stand-in.json` to each typed line. It knows no chess. It shows that a second
list of replacements works with `families/regex.family` and its own engine file, and that a right move, a wrong move, a
wrong result, silence, a crash and endless output reach the marker unchanged.

    python3 -I -B tests/families/check.py <driver> tests/families/regex/regex-stand-in.engine
