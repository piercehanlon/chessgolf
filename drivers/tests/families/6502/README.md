# 6502 family checks

`stand-in.asm` talks over the same serial chip as the lead engine and sends set
answers. The emulator's `--boot` types the behaviour to it.

    python3 -I -B ../check.py <driver> 6502-stand-in.engine

A real engine of the family is checked with its run folder from `build.py`:

    python3 -I -B ../check.py <driver> ../../../engines/<name>.engine --dir <run folder>

An engine with a `tool` line needs `CHESSGOLF_TOOLS`, the folder that holds the
tool.

The stand-in uses the serial port. The joystick and the picture are tried by the
checks of a real engine.
