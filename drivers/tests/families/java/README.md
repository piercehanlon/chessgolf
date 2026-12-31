# Stand-in for the java family

`StandIn.java` draws set answers, and `java-stand-in.engine` names it for [the family checks](../README.md). The family's
`host` line copies `drivers/java/` beside it, and its `read-only` line shows the Java library's settings in `/etc`. From
the `drivers` folder, after `cargo build --release`:

    python3 -I -B tests/families/check.py <driver> tests/families/java/java-stand-in.engine
