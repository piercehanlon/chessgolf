# Stand-in for the cpp family

`stand-in.cpp` sends set answers over UCI, and `cpp-stand-in.engine` names it for [the family checks](../README.md). From
the `drivers` folder, after `cargo build --release`:

    python3 -I -B tests/families/check.py <driver> tests/families/cpp/cpp-stand-in.engine
