//! Scripted drivers for the tests, written as shell commands.

/// A driver that states `can` after `uci` and runs `go` for each `go` line.
pub fn driver(can: &str, go: &str) -> String {
    let script = format!(
        r#"while read -r line; do
case "$line" in
uci) echo "id name fake"; printf "%s\n" "{can}"; echo uciok ;;
isready) echo readyok ;;
position*) position="$line" ;;
go*) {go} ;;
quit) exit 0 ;;
esac
done"#
    );
    // The command splitter has no escapes, so a single quote is written apart.
    format!("sh -c '{}'", script.replace('\'', "'\"'\"'"))
}

/// A driver that answers by the number of moves played: the first answer goes
/// to the first turn of its color, and so on. Each answer is shell code.
pub fn scripted(answers: &[(usize, &str)]) -> String {
    let arms: String = answers
        .iter()
        .map(|(plies, code)| format!("{plies}) {code} ;;\n"))
        .collect();
    let go = format!(
        "set -- $position; if [ $# -gt 2 ]; then n=$(($# - 3)); else n=0; fi; case $n in\n{arms}*) echo \"bestmove (none)\" ;;\nesac"
    );
    driver("", &go)
}
