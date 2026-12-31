# Stand-in for the csharp family

`StandIn.cs` sends set answers over UCI, and `csharp-stand-in.engine` names it for [the family checks](../README.md).
From the `drivers` folder, after `cargo build --release` and with `CHESSGOLF_TOOLS` set:

    python3 -I -B tests/families/check.py <driver> tests/families/csharp/csharp-stand-in.engine
