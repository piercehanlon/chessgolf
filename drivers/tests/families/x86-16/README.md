# 16-bit x86 stand-in

`stand-in.asm` reads keys and prints boards with the same BIOS calls as the
engines, knows no chess and behaves as [../README.md](../README.md) says.

    CHESSGOLF_TOOLS=<folder with unicorn and nasm> \
        python3 -I -B tests/families/check.py <driver> tests/families/x86-16/x86-16-stand-in.engine

The processor is Unicorn's and has no test of its own here.
