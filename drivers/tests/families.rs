//! The family checks of `families/check.py` pass a stand-in that does what it is
//! told, on each line connection, and fail one that does not.

mod common;

use std::path::Path;
use std::process::{Command, Output};

use common::scratch;

fn check(name: &str, engine: &str) -> Output {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let folder = scratch(&format!("standin-{name}"));
    std::fs::copy(tests.join("fakes/fake.py"), folder.join("fake.py")).unwrap();
    let file = folder.join("stand-in.engine");
    let engine = format!("format = 1\nname = stand-in\nsay.checkmate = I declare *\n{engine}\n");
    std::fs::write(&file, engine).unwrap();
    Command::new("python3")
        .args(["-I", "-B"])
        .arg(tests.join("families/check.py"))
        .arg(env!("CARGO_BIN_EXE_driver"))
        .arg(file)
        .env("CHESSGOLF_DRIVERS", env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap()
}

fn passes(name: &str, engine: &str) {
    let out = check(name, engine);
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{name}: {said}{out:?}");
    assert!(said.contains("12 of 12 checks passed"), "{name}: {said}");
}

#[test]
fn a_uci_stand_in_passes() {
    passes("uci", "family = python\nrun = python3 -I fake.py uci {how}");
}

#[test]
fn an_xboard_stand_in_passes() {
    passes(
        "xboard",
        "connection = xboard\nrun = python3 -I fake.py xboard2 {how}",
    );
}

#[test]
fn a_printed_board_stand_in_passes() {
    passes(
        "rows",
        "connection = text\ntext.board = rows\ntext.go =\nrun = python3 -I fake.py rows {how}",
    );
}

#[test]
fn a_stand_in_that_needs_the_position_passes() {
    passes(
        "fen",
        "family = python\nneeds = fen\nrun = python3 -I fake.py uci {how}",
    );
}

#[test]
fn a_stand_in_that_does_not_misbehave_is_found_out() {
    let out = check(
        "tame",
        "family = python\n# {how}\nrun = python3 -I fake.py uci ok",
    );
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "{said}");
    for name in [
        "a wrong move",
        "a wrong result",
        "silence",
        "a crash",
        "endless output",
    ] {
        assert!(said.contains(&format!("FAIL  {name}:")), "{name}: {said}");
    }
    assert!(said.contains("7 of 12 checks passed"), "{said}");
}
