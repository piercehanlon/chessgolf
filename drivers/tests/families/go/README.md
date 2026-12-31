# Stand-in for the go family

`stand-in.go` sends set answers over UCI, and `go-stand-in.engine` names it for [the family checks](../README.md). From
the `drivers` folder, after `cargo build --release` and with `CHESSGOLF_TOOLS` set:

    python3 -I -B tests/families/check.py <driver> tests/families/go/go-stand-in.engine
