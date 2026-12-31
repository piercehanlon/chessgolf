# Lua stand-in

`stand-in.lua` knows no chess. It shows that a second Lua program works with `families/lua.family` and its own engine
file, and that a right move, a wrong move, a wrong result, silence, a crash and endless output reach the marker
unchanged. It needs Lua 5.1.5 in the folder `lua51` under `$CHESSGOLF_TOOLS`.

    python3 -I -B tests/families/check.py <driver> tests/families/lua/lua-stand-in.engine
