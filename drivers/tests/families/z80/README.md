# Z80 stand-in

`stand-in.py` writes a ZX81 tape with a few hundred bytes of Z80 code that knows
no chess. It behaves as [../README.md](../README.md) says.

    python3 -I -B tests/families/check.py <driver> tests/families/z80/z80-stand-in.engine

The processor is checked apart, in [../../../emulator](../../../emulator):

    rustc -O --edition 2021 --crate-name emuz80 -o emuz80 zx81.rs
    python3 -I -B tests/z80_reference.py ./emuz80
    PYTHONPATH=... LD_LIBRARY_PATH=... python3 -B tests/z80_x86_flags.py ./emuz80

The first compares single instructions with a second reading of Zilog's
documented behaviour, the second the 8-bit arithmetic with the x86 of Unicorn.
No Z80 chip and no other Z80 emulator was compared.
