# Tests of the x86-64 family

`stand-in.asm` sends set answers. `x86-64-stand-in.engine` starts it as it is, and `avx512run-stand-in.engine` starts it
through the helper `drivers/x86-64/avx512run.c`. Both are for [the family checks](../README.md). The build needs a folder
that holds only `stand-in.asm`, and nasm in `$CHESSGOLF_TOOLS/nasm`. From the `drivers` folder, after
`cargo build --release`:

    mkdir <new folder>
    cp tests/families/x86-64/stand-in.asm <new folder>/
    CHESSGOLF_TOOLS=<tools> python3 -I -B tests/families/check.py <driver> \
        tests/families/x86-64/x86-64-stand-in.engine --dir <new folder>

Use a new folder for the second stand-in; the check copies the helper into it as `host/`.

`forms.c` tests the helper itself, against a description of each instruction in plain C. It runs 16,000 random
instructions of every supported form, with registers, addresses and contents chosen at random, and checks crashes,
refused instructions, the exit status, input and output:

    gcc -O2 -o forms forms.c
    gcc -O2 -o avx512run ../../../x86-64/avx512run.c
    mkdir <empty folder>
    ./forms $PWD/avx512run <nasm> <empty folder>
