//! Each connection, with fake engines: what an engine does is passed on or
//! reported, never corrected.

mod common;

use std::path::{Path, PathBuf};

use common::{scratch, Marker, ENDS};

const WORDS: &str = "say.checkmate = I declare *";

fn fakes() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fakes")
}

fn settings(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "uci" => ("uci", ""),
        "xboard1" => ("xboard", "clock = yes\nxboard.wait = 200"),
        "xboard2" => ("xboard", "clock = yes"),
        "rows" => (
            "text",
            "text.board = rows\ntext.go =\ntext.promo.q = 6\ntext.promo.n = 3",
        ),
        "cells" => (
            "text",
            "text.board = cells\ntext.rows = 2 3 4 5 6 7 8 9\n\
             text.columns = 3 5 7 9 11 13 15 17\ntext.new =\n\
             text.type = {from} {to}\ntext.quit = q",
        ),
        "typed" => (
            "text",
            "text.move = My answer: {move}\ntext.go = go\n\
             text.prompt = ready>\ntext.reject = What?",
        ),
        "xboard-sync" => ("xboard", "xboard.wait = 200\nxboard.sync = zzsync"),
        "bare" => ("text", "text.move = My answer: {move}\ntext.go = go"),
        _ => unreachable!(),
    }
}

fn start(kind: &str, how: &str) -> Marker {
    start_with(kind, how, "")
}

fn start_with(kind: &str, how: &str, keys: &str) -> Marker {
    start_in(kind, how, keys, &[])
}

fn start_in(kind: &str, how: &str, keys: &str, extra_options: &[&str]) -> Marker {
    let (connection, extra) = settings(kind);
    // The fake of a kind with a sign is that of protocol 1.
    let fake = if kind == "xboard-sync" {
        "xboard1"
    } else {
        kind
    };
    let engine = format!(
        "format = 1\nname = fake\ntitle = Fake\nconnection = {connection}\n\
         run = python3 -I fake.py {fake} '{how}'\n{WORDS}\n{extra}\n{keys}\n"
    );
    let options = [&["--no-isolate"], extra_options].concat();
    let mut marker = Marker::start(&engine, &fakes(), &options);
    marker.send("uci");
    marker.expect("uciok");
    marker.send("isready");
    marker.expect("readyok");
    marker.send("ucinewgame");
    marker
}

fn ask(marker: &mut Marker) {
    marker.send("position startpos moves e2e4");
    marker.send("go movetime 500");
}

const KINDS: [&str; 6] = ["uci", "xboard1", "xboard2", "rows", "cells", "typed"];

#[test]
fn a_move_is_passed_on() {
    for kind in KINDS {
        let mut marker = start(kind, "ok");
        ask(&mut marker);
        assert_eq!(
            marker.turn(),
            "bestmove e7e5",
            "{kind}: {:#?}",
            marker.tail()
        );
        assert!(
            marker
                .seen
                .iter()
                .any(|l| l.starts_with("info string raw ")),
            "{kind}"
        );
        marker.send("isready");
        marker.expect("readyok");
        marker.send("position startpos moves e2e4 e7e5 d2d4");
        marker.send("go wtime 9000 btime 9000 winc 100 binc 100");
        assert_eq!(
            marker.turn(),
            "bestmove d7d5",
            "{kind}: {:#?}",
            marker.tail()
        );
        marker.quit();
    }
}

#[test]
fn an_illegal_move_is_passed_on_unchanged() {
    // The typed fake prints one fixed move, so it is illegal when repeated.
    for kind in KINDS.into_iter().filter(|k| *k != "typed") {
        let mut marker = start(kind, "illegal");
        ask(&mut marker);
        assert_eq!(
            marker.turn(),
            "bestmove a1a8",
            "{kind}: {:#?}",
            marker.tail()
        );
        marker.quit();
    }
}

#[test]
fn a_wrong_ruling_is_passed_on_with_the_move() {
    for kind in KINDS {
        let mut marker = start(kind, "wrong-ruling");
        ask(&mut marker);
        assert_eq!(
            marker.turn(),
            "bestmove e7e5",
            "{kind}: {:#?}",
            marker.tail()
        );
        let raw = marker
            .seen
            .iter()
            .position(|l| l == "info string raw I declare checkmate");
        let raw = raw.unwrap_or_else(|| panic!("{kind}: {:#?}", marker.tail()));
        assert_eq!(
            marker.seen[raw + 1],
            "info string ruling checkmate",
            "{kind}"
        );
        marker.quit();
    }
}

#[test]
fn a_ruling_without_a_move_ends_the_turn() {
    for kind in KINDS {
        let mut marker = start(kind, "ruling-only");
        ask(&mut marker);
        marker.expect("info string ruling checkmate");
        // The driver waits on for a move until it is told to stop. A prompt
        // ends the answer of a typed engine.
        if kind != "typed" {
            assert_eq!(marker.find(&ENDS, 1), None, "{kind}");
            marker.send("stop");
        }
        assert_eq!(
            marker.turn(),
            "bestmove (none)",
            "{kind}: {:#?}",
            marker.tail()
        );
        marker.quit();
    }
}

#[test]
fn silence_stays_silence() {
    for kind in KINDS {
        let mut marker = start(kind, "silence");
        ask(&mut marker);
        let ended = marker.find(&ENDS, 2);
        assert_eq!(ended, None, "{kind}");
        marker.quit();
    }
}

#[test]
fn a_new_game_gives_up_a_silent_turn() {
    for kind in KINDS {
        let mut marker = start(kind, "silence");
        ask(&mut marker);
        assert_eq!(marker.find(&["bestmove"], 1), None, "{kind}");
        marker.send("ucinewgame");
        marker.send("isready");
        marker.expect("readyok");
        marker.quit();
    }
}

#[test]
fn a_crash_is_a_fault() {
    for kind in KINDS {
        let mut marker = start(kind, "crash");
        ask(&mut marker);
        assert_eq!(
            marker.turn(),
            "info string fault the engine stopped",
            "{kind}: {:#?}",
            marker.tail()
        );
        // The next game starts a fresh engine.
        marker.send("ucinewgame");
        marker.send("isready");
        marker.expect("readyok");
        marker.quit();
    }
}

const DROPPED: &str =
    "info string raw [driver] too much output: other lines of this turn are not shown";

#[test]
fn endless_output_is_dropped_and_ends_no_turn() {
    for kind in KINDS {
        let mut marker = start(kind, "flood");
        ask(&mut marker);
        marker.expect(DROPPED);
        assert_eq!(marker.find(&ENDS, 2), None, "{kind}: {:#?}", marker.tail());
        // Nothing more is shown.
        assert_eq!(marker.seen.last().unwrap(), DROPPED, "{kind}");
        // It still floods at the next command, so it is started again.
        marker.send("isready");
        marker.expect("readyok");
        marker.quit();
    }
}

#[test]
fn a_move_after_a_flood_is_passed_on() {
    for kind in ["uci", "xboard2", "typed"] {
        for much in ["flood", "long"] {
            let script = format!("script:{much}|{}", line(kind, "e7e5"));
            let mut marker = start(kind, &script);
            ask(&mut marker);
            assert_eq!(marker.turn(), "bestmove e7e5", "{kind} {much}");
            let shown = marker.seen.iter().filter(|l| l.ends_with("flood"));
            assert!(shown.count() <= 20_000, "{kind} {much}");
            assert!(marker.has(DROPPED), "{kind} {much}");
            // The engine answered, so it is kept.
            marker.send("isready");
            marker.expect("readyok");
            marker.quit();
        }
    }
}

#[test]
fn text_that_nobody_can_read_is_passed_on() {
    for kind in ["uci", "xboard1", "xboard2", "typed"] {
        let mut marker = start(kind, "garbage");
        ask(&mut marker);
        assert_eq!(
            marker.turn(),
            "bestmove zz99",
            "{kind}: {:#?}",
            marker.tail()
        );
        marker.quit();
    }
}

#[test]
fn a_board_change_that_fits_no_move_is_a_change() {
    for kind in ["rows", "cells"] {
        let mut marker = start(kind, "garbage");
        ask(&mut marker);
        let ended = marker.turn();
        // The cells engine replies by itself, so both moves might be there.
        let start = match kind {
            "rows" => "info string change the board change fits no single move",
            _ => "info string change ",
        };
        assert!(
            ended.starts_with(start),
            "{kind}: {ended}: {:#?}",
            marker.tail()
        );
        marker.quit();
    }
}

#[test]
fn a_turn_ends_with_one_line() {
    let mut marker = start("rows", "garbage");
    ask(&mut marker);
    assert!(marker.turn().starts_with("info string change"));
    marker.send("isready");
    marker.expect("readyok");
    // The next game starts a fresh engine.
    marker.send("ucinewgame");
    ask(&mut marker);
    assert!(marker.turn().starts_with("info string change"));
    marker.quit();

    let mut marker = start("xboard2", "refuse");
    marker.send("position startpos moves e2e4");
    std::thread::sleep(std::time::Duration::from_millis(300));
    marker.send("go movetime 500");
    assert!(marker.turn().starts_with("info string fault"));
    assert_eq!(marker.find(&ENDS, 2), None, "{:#?}", marker.tail());
    marker.quit();
}

/// What each way of writing an answer becomes: the rulings, then the move.
fn said(kind: &str, keys: &str, script: &str) -> Vec<String> {
    let mut marker = start_with(kind, &format!("script:{script}"), keys);
    ask(&mut marker);
    marker.turn();
    let lines = marker.seen.iter().filter(|l| {
        l.starts_with("info string ruling ") || ENDS.iter().any(|end| l.starts_with(end))
    });
    let found = lines
        .map(|l| l.trim_start_matches("info string ").to_string())
        .collect();
    marker.quit();
    found
}

/// The line that the fake of this connection prints for a move.
fn line(kind: &str, text: &str) -> String {
    match kind {
        "uci" => format!("bestmove {text}"),
        "typed" => format!("My answer: {text}"),
        _ => format!("move {text}"),
    }
}

#[test]
fn a_move_is_passed_on_as_written() {
    for kind in ["uci", "xboard2", "typed"] {
        for (text, sent) in [
            ("Nf3", "Nf3"),
            ("O-O", "O-O"),
            ("e1h1", "e1h1"),
            ("a1a1", "a1a1"),
            ("e7e8k", "e7e8k"),
            ("E7-E8=Q", "e7e8q"),
            ("e2e4+!?", "e2e4"),
            ("e2e4(=)", "e2e4"),
            ("e2e4 (=)", "e2e4"),
        ] {
            let found = said(kind, "", &line(kind, text));
            assert_eq!(found, [format!("bestmove {sent}")], "{kind}: {text}");
        }
    }
}

#[test]
fn a_mate_mark_is_a_ruling() {
    for kind in ["uci", "xboard2", "typed"] {
        for text in ["Qh7#", "Qh7++"] {
            assert_eq!(
                said(kind, "", &line(kind, text)),
                ["ruling checkmate", "bestmove Qh7"],
                "{kind}: {text}"
            );
        }
        assert_eq!(
            said(kind, "mark.mate = no", &line(kind, "Qh7#")),
            ["bestmove Qh7"],
            "{kind}"
        );
    }
}

#[test]
fn the_author_s_signs_are_translated() {
    let keys = "sign.resign = a1a1\nsign.none = pass";
    for kind in ["uci", "xboard2", "typed"] {
        assert_eq!(
            said(kind, keys, &line(kind, "a1a1")),
            ["ruling resign", "bestmove (none)"],
            "{kind}"
        );
        assert_eq!(
            said(kind, keys, &line(kind, "pass")),
            ["bestmove (none)"],
            "{kind}"
        );
    }
}

const SCORES: &str = "score.checkmate = * score mate 0\nscore.draw = * score cp 0";

#[test]
fn a_score_is_a_ruling_only_without_a_move() {
    let mate = "info depth 1 score mate 0";
    for empty in ["bestmove (none)", "bestmove 0000", "bestmove"] {
        assert_eq!(
            said("uci", SCORES, &format!("{mate}|{empty}")),
            ["ruling checkmate", "bestmove (none)"],
            "{empty}"
        );
    }
    let draw = "info depth 1 score cp 0|bestmove (none)";
    assert_eq!(
        said("uci", SCORES, draw),
        ["ruling draw", "bestmove (none)"]
    );
    // A move follows, a later score replaces it, or the engine crashes.
    assert_eq!(
        said("uci", SCORES, &format!("{mate}|bestmove e7e5")),
        ["bestmove e7e5"]
    );
    let later = format!("{mate}|info depth 2 score cp 31|bestmove (none)");
    assert_eq!(said("uci", SCORES, &later), ["bestmove (none)"]);
    let crash = said("uci", SCORES, &format!("{mate}|exit"));
    assert_eq!(crash, ["fault the engine stopped"]);
}

#[test]
fn a_bare_result_has_its_own_kind() {
    let keys = "say.white-wins = 1-0\nsay.black-wins = 0-1";
    assert_eq!(
        said("xboard2", keys, "1-0|move e7e5"),
        ["ruling white-wins", "bestmove e7e5"]
    );
    assert_eq!(
        said("uci", keys, "0-1|bestmove (none)"),
        ["ruling black-wins", "bestmove (none)"]
    );
}

#[test]
fn a_move_may_follow_a_ruling_after_its_time() {
    // The move takes two seconds, longer than it was given.
    assert_eq!(
        said("uci", "", "I declare checkmate|sleep|bestmove e7e5"),
        ["ruling checkmate", "bestmove e7e5"]
    );
}

#[test]
fn the_new_piece_is_left_out_for_an_engine_without_its_name() {
    for (kind, got) in [
        ("uci", "info string got position startpos moves a7b8"),
        ("xboard2", "got usermove a7b8"),
    ] {
        let mut marker = start_with(kind, "tell", "promo.name = no");
        marker.send("position startpos moves a7b8n");
        marker.send("go movetime 500");
        marker.turn();
        assert!(
            marker.has(&format!("info string raw {got}")),
            "{kind}: {:#?}",
            marker.seen
        );
        marker.quit();
    }
}

#[test]
fn a_board_is_compared_with_what_the_engine_showed() {
    // Its pawn stays a pawn.
    let mut marker = start("rows", "ok");
    marker.send("position startpos moves a2a7 h7h6 a7b8r");
    marker.send("go movetime 500");
    assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
    marker.quit();
    // The engine that replies by itself shows a pawn on the last row.
    let mut marker = start("cells", "ok");
    marker.send("position startpos moves a2b8r");
    marker.send("go movetime 500");
    assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
    marker.quit();
}

#[test]
fn a_line_board_that_breaks_off_is_a_limit() {
    let mut marker = start("rows", "half");
    ask(&mut marker);
    assert_eq!(
        marker.turn(),
        "info string limit the printed board is incomplete",
        "{:#?}",
        marker.tail()
    );
    marker.quit();
}

/// The connections that can enter a whole game, with each sign that the
/// engine has taken it in: `ping`, a line of its own, a prompt or quiet.
const REPLAY: [&str; 6] = ["xboard2", "xboard1", "xboard-sync", "typed", "bare", "rows"];

/// Enters three moves at once and asks for the answer.
fn replayed(kind: &str, how: &str, keys: &str) -> Marker {
    let mut marker = start_with(kind, how, keys);
    marker.send("position startpos moves a2a3 h7h6 b2b3");
    marker.send("go movetime 500");
    marker
}

#[test]
fn a_ruling_in_the_middle_of_a_replay_is_only_shown() {
    for kind in REPLAY {
        // The fake of rows prints the ruling after the board of that move.
        for count in [1, 2] {
            let mut marker = replayed(kind, &format!("say-after:{count}"), "");
            assert_eq!(marker.turn(), "bestmove e7e5", "{kind} {count}");
            assert!(
                marker.has("info string raw I declare checkmate"),
                "{kind} {count}: {:#?}",
                marker.seen
            );
            assert!(
                !marker.has("info string ruling checkmate"),
                "{kind} {count}: {:#?}",
                marker.seen
            );
            assert!(
                marker.has("info string earlier checkmate"),
                "{kind} {count}: {:#?}",
                marker.seen
            );
            marker.quit();
        }
    }
}

#[test]
fn a_ruling_after_the_last_move_of_a_replay_counts() {
    for kind in REPLAY {
        let mut marker = replayed(kind, "say-after:3", "");
        assert_eq!(
            marker.turn(),
            "bestmove e7e5",
            "{kind}: {:#?}",
            marker.tail()
        );
        let ruled = marker.has("info string ruling checkmate");
        assert!(ruled, "{kind}: {:#?}", marker.seen);
        marker.quit();
    }
}

#[test]
fn a_score_from_a_replay_does_not_count() {
    let keys = "score.checkmate = * score mate 0";
    for kind in ["xboard2", "xboard1", "xboard-sync"] {
        let mut marker = replayed(kind, "score-after:1", keys);
        assert_eq!(marker.turn(), "bestmove (none)", "{kind}");
        assert!(
            !marker.has("info string ruling checkmate"),
            "{kind}: {:#?}",
            marker.seen
        );
        marker.quit();
    }
}

#[test]
fn the_memory_option_replaces_the_limit_of_the_engine_file() {
    let folder = scratch("memory");
    std::fs::write(
        folder.join("hog.py"),
        "import sys\nprint('uciok', flush=True)\nfor line in sys.stdin:\n    \
         if line.startswith('go'):\n        data = bytearray(300 << 20)\n        \
         print('bestmove e7e5', flush=True)\n",
    )
    .unwrap();
    let engine = "format = 1\nname = fake\nconnection = uci\nmemory = 100\n\
                  run = python3 -I hog.py\n";
    for (option, expected) in [
        (&[][..], "info string fault the engine stopped"),
        (&["--memory", "0"][..], "bestmove e7e5"),
        (&["--memory", "1000"][..], "bestmove e7e5"),
    ] {
        let mut marker = Marker::start(engine, &folder, option);
        ask(&mut marker);
        assert_eq!(marker.turn(), expected, "{option:?}: {:#?}", marker.tail());
        marker.quit();
    }
}

#[test]
fn a_move_that_is_not_taken_is_a_fault() {
    for (kind, how) in [
        ("xboard1", "refuse"),
        ("xboard2", "refuse"),
        ("typed", "refuse"),
    ] {
        let mut marker = start(kind, how);
        marker.send("position startpos moves e2e4");
        // Let the engine's answer arrive before the next command does.
        std::thread::sleep(std::time::Duration::from_millis(300));
        marker.send("go movetime 500");
        let ended = marker.turn();
        assert!(
            ended.starts_with("info string fault"),
            "{kind}: {ended}: {:#?}",
            marker.tail()
        );
        marker.quit();
    }
}

#[test]
fn lines_are_forwarded_unchanged() {
    let mut marker = start("uci", "ok");
    ask(&mut marker);
    marker.turn();
    assert!(marker.has("info string raw info  depth 1\tscore cp 0"));
    assert!(marker.has("info string raw bestmove e7e5"));
    marker.quit();
}

#[test]
fn says_what_the_engine_can_do() {
    let engine = "format = 1\nname = fake\ntitle = A Title\nconnection = uci\n\
                  run = python3 -I fake.py uci ok\ncolor = black\nclock = yes\n";
    let mut marker = Marker::start(engine, &fakes(), &["--no-isolate"]);
    marker.send("uci");
    marker.expect("uciok");
    for line in [
        concat!("id name chessgolf-driver ", env!("CARGO_PKG_VERSION")),
        "info string can color black",
        "info string can setup no",
        "info string can clock yes",
    ] {
        assert!(marker.has(line), "{line}: {:#?}", marker.seen);
    }
    marker.quit();
}

#[test]
fn a_typed_promotion_uses_the_engine_s_own_form() {
    let mut marker = start("rows", "ok");
    // The fake turns "6" into a queen, so the board shows what was asked.
    marker.send("position startpos moves a2a7 h7h6 a7b8q");
    marker.send("go movetime 500");
    assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
    marker.quit();
}

#[test]
fn a_move_after_a_ruling_may_take_the_whole_seconds_of_st() {
    let mut marker = start("xboard2", "late");
    marker.send("position startpos moves e2e4");
    marker.send("go movetime 100");
    assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
    assert!(marker.has("info string ruling checkmate"));
    marker.quit();
}

#[test]
fn a_no_break_space_is_an_empty_square() {
    let mut marker = start("cells", "nbsp");
    ask(&mut marker);
    assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
    marker.quit();
}

#[test]
fn one_board_with_both_moves_is_read() {
    let mut marker = start("cells", "in-check");
    ask(&mut marker);
    assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
    marker.send("position startpos moves e2e4 e7e5 d2d4");
    marker.send("go movetime 500");
    assert_eq!(marker.turn(), "bestmove d7d5", "{:#?}", marker.tail());
    marker.quit();
}

#[test]
fn a_screen_with_squares_left_out_is_read_as_it_shows() {
    for (how, expected) in [
        // Without a cleared screen, the old sign stays on the square.
        ("half", "bestmove e7e5"),
        // After one, a square that was never drawn is blank, and the last
        // drawing of a square wins.
        ("wins", "bestmove e7e5"),
        (
            "vanishes",
            "info string change the board change fits no single move: e7",
        ),
    ] {
        let mut marker = start("cells", how);
        ask(&mut marker);
        assert_eq!(marker.turn(), expected, "{how}: {:#?}", marker.tail());
        marker.quit();
    }
}

#[test]
fn a_cleared_screen_starts_a_new_board() {
    let mut marker = start("cells", "redrawn");
    ask(&mut marker);
    assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
    marker.quit();
}

#[test]
fn what_the_engine_changes_beside_its_move_is_a_change() {
    // The typed move is known in full, so anything else is the engine's own:
    // here it also removes a pawn of its own, or moves a piece of the other side.
    for how in ["takes-another", "moves-another"] {
        let mut marker = start("cells", how);
        ask(&mut marker);
        let ended = marker.turn();
        assert!(
            ended.starts_with("info string change "),
            "{how}: {ended}: {:#?}",
            marker.tail()
        );
        marker.quit();
    }
}

/// Plays White's moves one at a time and checks each answer. Each board shows
/// White's move and the answer together.
fn special_game(how: &str, turns: &[(&str, &str)]) {
    let mut marker = start("cells", how);
    let mut moves = String::new();
    for (i, (typed, answer)) in turns.iter().enumerate() {
        moves.push_str(typed);
        marker.send(&format!("position startpos moves {moves}"));
        marker.send("go movetime 500");
        if how.ends_with("-only") && i + 1 == turns.len() {
            assert_eq!(marker.find(&ENDS, 1), None, "{how}: {:#?}", marker.tail());
            marker.send("stop");
        }
        assert_eq!(
            marker.turn(),
            *answer,
            "{how}: {typed}: {:#?}",
            marker.tail()
        );
        moves.push_str(&format!(" {} ", answer.trim_start_matches("bestmove ")));
    }
    marker.quit();
}

#[test]
fn castling_and_en_passant_are_read_off_one_board_with_the_answer() {
    let short = [
        ("e2e4", "bestmove a7a6"),
        ("g1f3", "bestmove a6a5"),
        ("f1e2", "bestmove a5a4"),
        ("e1g1", "bestmove h7h6"),
    ];
    let long = [
        ("d2d4", "bestmove a7a6"),
        ("b1c3", "bestmove a6a5"),
        ("c1f4", "bestmove a5a4"),
        ("d1d2", "bestmove h7h6"),
        ("e1c1", "bestmove h6h5"),
    ];
    let passant = [
        ("e2e4", "bestmove a7a6"),
        ("e4e5", "bestmove d7d5"),
        ("e5d6", "bestmove h7h6"),
    ];
    for (how, turns) in [
        ("short", &short[..]),
        ("long", &long),
        ("passant", &passant),
    ] {
        special_game(how, turns);
        // The engine changes nothing after that move: there is no answer.
        let mut only = turns.to_vec();
        only.last_mut().unwrap().1 = "bestmove";
        special_game(&format!("{how}-only"), &only);
    }
}

#[test]
fn stop_ends_a_turn_at_once() {
    for kind in KINDS {
        let mut marker = start(kind, "silence");
        // Without a turn it does nothing.
        marker.send("stop");
        ask(&mut marker);
        assert_eq!(marker.find(&ENDS, 1), None, "{kind}");
        marker.send("stop");
        assert_eq!(marker.turn(), "bestmove", "{kind}: {:#?}", marker.tail());
        marker.send("stop");
        marker.send("isready");
        marker.expect("readyok");
        assert_eq!(
            marker
                .seen
                .iter()
                .filter(|l| l.starts_with("bestmove"))
                .count(),
            1
        );
        // A stop right behind `go` counts for that turn.
        marker.send("ucinewgame");
        ask(&mut marker);
        marker.send("stop");
        assert_eq!(marker.turn(), "bestmove", "{kind}: {:#?}", marker.tail());
        marker.quit();
    }
}

#[test]
fn a_late_move_never_reaches_the_next_turn() {
    // "think-on" answers `stop`, and "think" moves later whatever it is told.
    for (kind, how) in [
        ("uci", "think"),
        ("uci", "think-on"),
        ("xboard2", "think"),
        ("xboard1", "think"),
    ] {
        let mut marker = start(kind, how);
        ask(&mut marker);
        marker.expect("info string ruling checkmate");
        marker.send("stop");
        assert_eq!(marker.turn(), "bestmove (none)", "{kind} {how}");
        marker.send("ucinewgame");
        marker.send("position startpos moves d2d4");
        std::thread::sleep(std::time::Duration::from_millis(1200));
        marker.send("go movetime 500");
        assert_eq!(
            marker.turn(),
            "bestmove e7e5",
            "{kind} {how}: {:#?}",
            marker.tail()
        );
        marker.quit();
    }
}

#[test]
fn a_move_after_a_ruling_may_take_longer_than_the_move_time_and_five_seconds() {
    assert_eq!(
        said("uci", "", "I declare checkmate|nap|bestmove e7e5"),
        ["ruling checkmate", "bestmove e7e5"]
    );
}

#[test]
fn the_wait_after_a_ruling_ends_with_the_answer_limit() {
    let mut marker = start_in("xboard2", "ruling-only", "", &["--answer-limit", "1"]);
    ask(&mut marker);
    assert_eq!(marker.turn(), "bestmove (none)", "{:#?}", marker.tail());
    marker.quit();
}

#[test]
fn an_answer_without_a_move_and_without_a_ruling_is_bare() {
    let mut marker = start("rows", "same");
    ask(&mut marker);
    assert_eq!(marker.turn(), "bestmove", "{:#?}", marker.tail());
    marker.quit();
    // Empty moves of the engine's own.
    for (kind, text) in [
        ("uci", "bestmove"),
        ("uci", "bestmove 0000"),
        ("xboard2", "move @@@@"),
    ] {
        assert_eq!(said(kind, "", text), ["bestmove (none)"], "{text}");
    }
}

#[test]
fn an_illegal_move_line_is_a_refusal_only_of_a_move_that_was_sent() {
    for text in [
        "Illegal move",
        "Illegal move.",
        "Illegal move (in check)",
        "Illegal move: e2e4",
        "Illegal move (in check): e2e4",
    ] {
        let mut marker = start("xboard2", &format!("on/usermove/{text}"));
        ask(&mut marker);
        assert_eq!(
            marker.turn(),
            "info string fault refused e2e4",
            "{text}: {:#?}",
            marker.tail()
        );
        marker.quit();
    }
    for (word, text) in [
        ("st", "Illegal move"),
        ("st", "Illegal move: st 1"),
        ("usermove", "Illegal move: force"),
        ("usermove", "Illegal move: zzsync"),
        ("usermove", "Illegal move: d7d5"),
    ] {
        let mut marker = start("xboard2", &format!("on/{word}/{text}"));
        ask(&mut marker);
        // The line is only shown, and the move is taken as usual.
        assert_eq!(
            marker.turn(),
            "bestmove e7e5",
            "{text}: {:#?}",
            marker.tail()
        );
        marker.quit();
    }
}

#[test]
fn a_refused_move_is_named_as_the_marker_sent_it() {
    // Several moves at once: named by the line, or not known.
    for (kind, how, moves, keys, expected) in [
        (
            "xboard2",
            "on/usermove/Illegal move: h7h6",
            "a2a3 h7h6 b2b3",
            "",
            "refused h7h6",
        ),
        (
            "xboard1",
            "on/a2a3/Illegal move",
            "a2a3 h7h6 b2b3",
            "",
            "refused",
        ),
        (
            "xboard2",
            "on/usermove/Illegal move: a7b8",
            "a7b8n",
            "promo.name = no",
            "refused a7b8n",
        ),
        ("typed", "refuse", "e2e4", "", "refused e2e4"),
        // Its board stays as it was.
        ("rows", "deaf", "e2e4", "", "refused e2e4"),
        ("cells", "ignore", "e2e4", "", "refused e2e4"),
    ] {
        let mut marker = start_with(kind, how, keys);
        marker.send(&format!("position startpos moves {moves}"));
        marker.send("go movetime 500");
        assert_eq!(
            marker.turn(),
            format!("info string fault {expected}"),
            "{kind} {how}: {:#?}",
            marker.tail()
        );
        marker.quit();
    }
}

#[test]
fn a_score_that_nothing_names_is_shown() {
    let script = "info depth 1 score cp -5|bestmove (none)";
    for (keys, expected) in [(SCORES, true), ("", true)] {
        let mut marker = start_with("uci", &format!("script:{script}"), keys);
        ask(&mut marker);
        assert_eq!(marker.turn(), "bestmove (none)");
        let shown = marker.has("info string raw unnamed score: info depth 1 score cp -5");
        assert_eq!(shown, expected, "{keys}: {:#?}", marker.seen);
        marker.quit();
    }
    let mut marker = start_with(
        "uci",
        "script:info depth 1 score cp 0|bestmove (none)",
        SCORES,
    );
    ask(&mut marker);
    marker.turn();
    assert!(!marker.seen.iter().any(|l| l.contains("unnamed score")));
    marker.quit();
}

#[test]
fn the_emulator_connection_is_not_available() {
    let engine = "format = 1\nname = fake\nconnection = emulator\n";
    let mut marker = Marker::start(engine, &fakes(), &["--no-isolate"]);
    assert_eq!(
        marker.turn(),
        "info string limit the emulator connection is not available in this version"
    );
}

#[test]
fn the_engine_runs_isolated_by_default() {
    let folder = scratch("isolated");
    std::fs::copy(fakes().join("fake.py"), folder.join("fake.py")).unwrap();
    for kind in ["uci", "rows"] {
        let (connection, extra) = settings(kind);
        let engine = format!(
            "format = 1\nname = fake\nconnection = {connection}\n\
             run = python3 -I fake.py {kind} ok\n{extra}\n"
        );
        let mut marker = Marker::start(&engine, &folder, &[]);
        ask(&mut marker);
        assert_eq!(
            marker.turn(),
            "bestmove e7e5",
            "{kind}: {:#?}",
            marker.tail()
        );
        marker.quit();
    }
}

#[test]
fn every_engine_file_loads() {
    let engines = Path::new(env!("CARGO_MANIFEST_DIR")).join("engines");
    let mut count = 0;
    for entry in std::fs::read_dir(engines).unwrap() {
        let file = entry.unwrap().path();
        let text = std::fs::read_to_string(&file).unwrap();
        // Nothing is sent that would start the engine.
        let mut marker = Marker::start(&text, &fakes(), &["--no-isolate"]);
        marker.send("quit");
        assert_eq!(marker.find(&ENDS, 2), None, "{file:?}");
        count += 1;
    }
    // The six of the pilot, and those added since.
    assert!(count >= 6, "{count}");
}

fn web(how: &str, extra: &[&str]) -> Marker {
    web_with(how, extra, "")
}

fn web_with(how: &str, extra: &[&str], keys: &str) -> Marker {
    let folder = scratch(&format!("web-{how}"));
    let page = std::fs::read_to_string(fakes().join("page.html")).unwrap();
    for (name, white) in [("black.html", "false"), ("white.html", "true")] {
        let text = page.replace("@HOW@", how).replace("@WHITE@", white);
        std::fs::write(folder.join(name), text).unwrap();
    }
    let engine = format!(
        "format = 1\nname = fake\nconnection = web\nweb.page.black = black.html\n\
         web.page.white = white.html\nweb.square = [id=\"{{0x88}}\"]\nweb.message = #q\n\
         web.king = K\nweb.letter.q = Q\nweb.letter.n = N\n\
         web.promote.q = #p button:text-is(\"Q\")\nweb.promote.n = #p button:text-is(\"N\")\n{WORDS}\n{keys}\n"
    );
    let mut marker = Marker::start(&engine, &folder, extra);
    marker.send("uci");
    marker.expect("uciok");
    marker.send("ucinewgame");
    marker
}

#[test]
#[ignore = "needs Playwright: set CHESSGOLF_PLAYWRIGHT and PLAYWRIGHT_BROWSERS_PATH"]
fn the_web_connection_passes_on_and_reports() {
    for (how, expected) in [
        ("ok", "bestmove e7e5"),
        ("illegal", "bestmove a1a8"),
        ("wrong-ruling", "bestmove e7e5"),
        ("ruling-only", "bestmove (none)"),
        ("crash", "bestmove"),
        (
            "garbage",
            "info string change the board change fits no single move",
        ),
    ] {
        let mut marker = web(how, &["--no-isolate"]);
        ask(&mut marker);
        // Without a move, only `stop` ends the turn.
        if how == "crash" {
            marker.expect("info string raw page error: boom");
            assert_eq!(marker.find(&ENDS, 4), None, "{:#?}", marker.tail());
            marker.send("stop");
        } else if how == "ruling-only" {
            marker.expect("info string ruling checkmate");
            marker.send("stop");
        }
        let ended = marker.turn();
        assert!(ended.starts_with(expected), "{how}: {:#?}", marker.tail());
        if how.ends_with("ruling") || how == "ruling-only" {
            assert!(marker.has("info string ruling checkmate"), "{how}");
        }
        marker.quit();
    }
    let mut marker = web("flood", &["--no-isolate"]);
    ask(&mut marker);
    marker.expect(DROPPED);
    assert_eq!(marker.find(&ENDS, 2), None, "{:#?}", marker.tail());
    marker.quit();
    let mut marker = web("silence", &["--no-isolate"]);
    ask(&mut marker);
    assert_eq!(marker.find(&ENDS, 3), None);
    marker.quit();
}

#[test]
#[ignore = "needs Playwright: set CHESSGOLF_PLAYWRIGHT and PLAYWRIGHT_BROWSERS_PATH"]
fn a_page_that_answers_at_once_may_move_a_second_piece_with_the_typed_one() {
    let mut marker = web("two", &["--no-isolate"]);
    let mut moves = String::from("position startpos moves");
    for (typed, reply) in [("g1f3", "e7e5"), ("f1c4", "d7d5"), ("e1g1", "c7c5")] {
        moves = format!("{moves} {typed}");
        marker.send(&moves);
        marker.send("go movetime 500");
        assert_eq!(
            marker.turn(),
            format!("bestmove {reply}"),
            "{:#?}",
            marker.tail()
        );
        moves = format!("{moves} {reply}");
    }
    marker.quit();
}

#[test]
#[ignore = "needs Playwright: set CHESSGOLF_PLAYWRIGHT and PLAYWRIGHT_BROWSERS_PATH"]
fn a_typed_promotion_clicks_the_button_of_the_piece() {
    for piece in ["q", "n"] {
        let mut marker = web("ok", &["--no-isolate"]);
        marker.send(&format!("position startpos moves a2b8{piece}"));
        marker.send("go movetime 500");
        assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
        marker.quit();
    }
}

#[test]
#[ignore = "needs Playwright: set CHESSGOLF_PLAYWRIGHT and PLAYWRIGHT_BROWSERS_PATH"]
fn a_page_that_draws_late_is_not_guessed_at() {
    let mut marker = web("late", &["--no-isolate"]);
    ask(&mut marker);
    assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
    marker.quit();
    // With "late-takes", d7 to c6 would also fit the change.
    for how in ["late-takes", "late-moves"] {
        let mut marker = web(how, &["--no-isolate"]);
        ask(&mut marker);
        let ended = marker.turn();
        assert!(
            ended.starts_with("info string limit one board shows both moves"),
            "{how}: {ended}: {:#?}",
            marker.tail()
        );
        marker.quit();
    }
}

#[test]
#[ignore = "needs Playwright: set CHESSGOLF_PLAYWRIGHT and PLAYWRIGHT_BROWSERS_PATH"]
fn the_web_connection_runs_isolated_and_plays_white() {
    let mut marker = web("ok", &[]);
    marker.send("position startpos");
    marker.send("go movetime 500");
    assert_eq!(marker.turn(), "bestmove d2d4", "{:#?}", marker.tail());
    marker.send("ucinewgame");
    ask(&mut marker);
    assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
    let blocked = "info string raw network blocked";
    assert!(marker.has(blocked) || marker.find(&[blocked], 5).is_some());
    // A second turn in the same game keeps the page.
    marker.send("position startpos moves e2e4 e7e5 d2d4");
    marker.send("go movetime 500");
    assert_eq!(marker.turn(), "bestmove d7d5", "{:#?}", marker.tail());
    marker.quit();
}

#[test]
#[ignore = "needs Playwright: set CHESSGOLF_PLAYWRIGHT and PLAYWRIGHT_BROWSERS_PATH"]
fn a_standing_message_is_sent_once_in_every_turn() {
    let message = "info string raw I declare checkmate";
    for (how, second) in [("standing", "bestmove d7d5"), ("done", "bestmove (none)")] {
        let mut marker = web(how, &["--no-isolate"]);
        ask(&mut marker);
        assert_eq!(
            marker.turn(),
            "bestmove e7e5",
            "{how}: {:#?}",
            marker.tail()
        );
        assert_eq!(marker.seen.iter().filter(|l| *l == message).count(), 1);
        marker.seen.clear();
        marker.send("position startpos moves e2e4 e7e5 d2d4");
        marker.send("go movetime 500");
        if how == "done" {
            assert_eq!(marker.find(&ENDS, 4), None);
            marker.send("stop");
        }
        assert_eq!(marker.turn(), second, "{how}: {:#?}", marker.tail());
        let times = marker.seen.iter().filter(|l| *l == message).count();
        assert_eq!(times, 1, "{how}: {:#?}", marker.seen);
        assert!(marker.has("info string ruling checkmate"), "{how}");
        marker.quit();
    }
}

#[test]
#[ignore = "needs Playwright: set CHESSGOLF_PLAYWRIGHT and PLAYWRIGHT_BROWSERS_PATH"]
fn a_script_error_is_shown_and_is_no_stop() {
    // It throws while it loads and in every turn, and plays.
    let mut marker = web("throws", &["--no-isolate"]);
    let mut moves = String::from("position startpos moves");
    for (typed, reply) in [("e2e4", "e7e5"), ("d2d4", "d7d5")] {
        moves = format!("{moves} {typed}");
        marker.send(&moves);
        marker.send("go movetime 500");
        assert_eq!(
            marker.turn(),
            format!("bestmove {reply}"),
            "{:#?}",
            marker.tail()
        );
        moves = format!("{moves} {reply}");
    }
    for error in ["load", "turn", "rejected"] {
        let line = format!("info string raw page error: {error}");
        assert!(marker.has(&line), "{error}: {:#?}", marker.seen);
    }
    // The bridge's own lines are not the engine's.
    assert!(marker.has("info string note web: the browser started"));
    marker.quit();
}

#[test]
#[ignore = "needs Playwright: set CHESSGOLF_PLAYWRIGHT and PLAYWRIGHT_BROWSERS_PATH"]
fn a_page_may_draw_after_the_click() {
    let mut marker = web("slow-draw", &["--no-isolate"]);
    ask(&mut marker);
    assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
    marker.quit();
    let mut marker = web("frozen", &["--no-isolate"]);
    ask(&mut marker);
    assert_eq!(
        marker.turn(),
        "info string fault refused e2e4",
        "{:#?}",
        marker.tail()
    );
    marker.quit();
}

#[test]
#[ignore = "needs Playwright: set CHESSGOLF_PLAYWRIGHT and PLAYWRIGHT_BROWSERS_PATH"]
fn a_page_without_names_for_new_pieces_gets_no_click_on_a_button() {
    let mut marker = web_with("ok", &["--no-isolate"], "promo.name = no");
    marker.send("position startpos moves a2b8n");
    marker.send("go movetime 500");
    // The fake asks which piece, gets no answer and so does not reply.
    assert_eq!(marker.find(&ENDS, 4), None, "{:#?}", marker.tail());
    marker.quit();
}

/// A page that shows pictures, numbers its squares on a board of 10 by 12 and
/// has two signs for the king. `keys` adds the lines of the engine file.
fn pictures(how: &str, keys: &str) -> Marker {
    let folder = scratch(&format!("web-pictures-{how}"));
    let page = std::fs::read_to_string(fakes().join("pictures.html")).unwrap();
    std::fs::write(folder.join("black.html"), page.replace("@HOW@", how)).unwrap();
    let engine = format!(
        "format = 1\nname = fake\nconnection = web\nweb.page.black = black.html\n\
         web.square = [id=\"u{{mailbox-up}}\"]\nweb.read = data-p\nweb.empty = 0\n\
         web.white = 1p 1r 1n 1b 1q 1k\nweb.king = 1k 2k\nweb.letter.q = 1q 2q\n\
         web.letter.n = 1n 2n\nweb.start.1 = #start\n{keys}\n"
    );
    let mut marker = Marker::start(&engine, &folder, &["--no-isolate"]);
    marker.send("uci");
    marker.expect("uciok");
    marker.send("ucinewgame");
    marker
}

/// Plays each typed move and expects the reply after it.
fn plays(mut marker: Marker, turns: &[(&str, &str)]) {
    let mut moves = String::from("position startpos moves");
    for (typed, reply) in turns {
        moves = format!("{moves} {typed}");
        marker.send(&moves);
        marker.send("go movetime 500");
        let expected = format!("bestmove {reply}");
        assert_eq!(marker.turn(), expected, "{:#?}", marker.tail());
        moves = format!("{moves} {reply}");
    }
    marker.quit();
}

const PROMOTIONS: &str = "web.promote.q = #t option:nth-child(1)\n\
                          web.promote.n = #t option:nth-child(2)";

#[test]
#[ignore = "needs Playwright: set CHESSGOLF_PLAYWRIGHT and PLAYWRIGHT_BROWSERS_PATH"]
fn a_page_with_pictures_and_two_king_signs_is_read() {
    // The new piece is set in the list before the move, and Black castles.
    let mut marker = pictures("plain", PROMOTIONS);
    marker.send("position startpos moves a7a8n");
    marker.send("go movetime 500");
    assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
    assert!(
        marker.has("info string raw new piece 1n"),
        "{:#?}",
        marker.seen
    );
    marker.send("position startpos moves a7a8n e7e5 b2b4");
    marker.send("go movetime 500");
    assert_eq!(marker.turn(), "bestmove e8g8", "{:#?}", marker.tail());
    marker.quit();
}

#[test]
#[ignore = "needs Playwright: set CHESSGOLF_PLAYWRIGHT and PLAYWRIGHT_BROWSERS_PATH"]
fn a_move_may_be_typed_as_keys() {
    // The page answers in the task of the last key, makes a queen itself and
    // shows the new piece, or the rook of a castling, with the answer.
    let keys = "web.keys = {from}{to}\npromo.name = no";
    plays(
        pictures("keys", keys),
        &[("a7a8", "e7e5"), ("b2b4", "e8g8")],
    );
    plays(
        pictures("keys", keys),
        &[("e1g1", "e7e5"), ("b2b4", "e8g8")],
    );
}

#[test]
#[ignore = "needs Playwright: set CHESSGOLF_PLAYWRIGHT and PLAYWRIGHT_BROWSERS_PATH"]
fn a_page_that_moves_in_steps_is_read_when_it_stands_still() {
    let keys = format!("{PROMOTIONS}\nweb.ready = #turn\nweb.settle = 600");
    let marker = pictures("steps", &keys);
    plays(marker, &[("a2a4", "e7e5"), ("b2b4", "e8g8")]);
}

#[test]
#[ignore = "needs Playwright: set CHESSGOLF_PLAYWRIGHT and PLAYWRIGHT_BROWSERS_PATH"]
fn a_piece_that_is_only_lifted_is_a_refusal() {
    let mut marker = pictures("lifts", "");
    ask(&mut marker);
    assert_eq!(
        marker.turn(),
        "info string fault refused e2e4",
        "{:#?}",
        marker.tail()
    );
    marker.quit();
}

#[test]
#[ignore = "needs Node"]
fn the_web_bridge_reads_the_same_shapes() {
    let drivers = Path::new(env!("CARGO_MANIFEST_DIR"));
    let done = std::process::Command::new("node")
        .arg(drivers.join("tests/shapes.mjs"))
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
}

const FEN: &str = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";

/// Asks an engine with `needs = fen` twice, as the marker does for two turns.
fn asked_by_position(kind: &str, how: &str, keys: &str) -> Marker {
    let mut marker = start_with(kind, how, &format!("needs = fen\n{keys}"));
    assert!(marker.has("info string needs fen"), "{:#?}", marker.tail());
    marker.send(&format!("position fen {FEN}"));
    marker.send("go movetime 500");
    assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
    marker
}

#[test]
fn a_uci_engine_that_needs_the_position_gets_it_without_moves() {
    let marker = asked_by_position("uci", "tell", "");
    let got = format!("info string raw info string got position fen {FEN}");
    assert!(marker.has(&got), "{:#?}", marker.tail());
    marker.quit();
}

#[test]
fn a_typed_engine_gets_the_position_before_each_move() {
    let mut marker = asked_by_position("typed", "tell", "text.position = setboard {fen}");
    let got = format!("info string raw got setboard {FEN}");
    assert!(marker.has(&got), "{:#?}", marker.tail());
    // The next turn: a later position, with the other move number.
    let later = "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2";
    marker.send(&format!("position fen {later}"));
    marker.send("go movetime 500");
    assert_eq!(marker.turn(), "bestmove d7d5", "{:#?}", marker.tail());
    let got = format!("info string raw got setboard {later}");
    assert!(marker.has(&got), "{:#?}", marker.tail());
    marker.quit();
}

#[test]
fn a_printed_board_is_compared_with_the_one_shown_for_the_position() {
    asked_by_position("rows", "ok", "text.position = fen {fen}").quit();
}

#[test]
fn only_an_engine_that_needs_the_position_takes_one() {
    let mut marker = start("uci", "ok");
    marker.send(&format!("position fen {FEN}"));
    let line = marker.turn();
    assert!(line.starts_with("info string limit "), "{line}");
    marker.quit();
    let mut marker = start_with("uci", "ok", "needs = fen");
    ask(&mut marker);
    let line = marker.turn();
    assert!(line.starts_with("info string limit "), "{line}");
    marker.quit();
}

/// A tool of the owner is shown inside the sandbox, at a place without its path.
#[test]
fn a_tool_is_shown_to_the_engine_under_tools() {
    let tools = scratch("tools");
    std::fs::create_dir_all(tools.join("kit-1.0")).unwrap();
    let fake = std::fs::read(fakes().join("fake.py")).unwrap();
    std::fs::write(tools.join("kit-1.0/fake.py"), fake).unwrap();
    let engine = "format = 1\nname = fake\nconnection = uci\ntool = kit-1.0\n\
        run = python3 -I /tools/kit-1.0/fake.py uci ok\n";
    let folder = scratch("tool-run");
    let mut marker = Marker::start_with_tools(&tools, engine, &folder, &[]);
    marker.send("uci");
    marker.expect("uciok");
    ask(&mut marker);
    assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
    marker.quit();
}

#[test]
fn a_uci_engine_can_be_sent_its_own_go_line() {
    let keys = "uci.go = go wtime {movetime} btime {movetime}";
    let mut marker = start_with("uci", "clock-only", keys);
    ask(&mut marker);
    assert_eq!(marker.turn(), "bestmove e7e5", "{:#?}", marker.tail());
    // The marker's own clock line is left as it is.
    marker.send("position startpos moves e2e4 e7e5 d2d4");
    marker.send("go wtime 9000 btime 8000 winc 100 binc 100");
    assert_eq!(marker.turn(), "bestmove d7d5", "{:#?}", marker.tail());
    marker.quit();
    // Without the key, such an engine gets no clock and gives no answer.
    let mut marker = start("uci", "clock-only");
    ask(&mut marker);
    assert_eq!(marker.find(&["bestmove"], 2), None);
    marker.quit();
}

/// An engine that names the squares for one color as seen from the other side.
/// Every answer for that color is turned, legal or not, and no other.
#[test]
fn an_engine_that_turns_the_board_for_one_color_is_read_in_the_boards_squares() {
    let black = format!("position fen {FEN}");
    let white = format!("position fen {}", FEN.replace(" b ", " w "));
    for (said, turned) in [
        ("d2d4", "e7e5"),
        ("a1a1", "h8h8"),
        ("b7b8q", "g2g1q"),
        ("zz99", "zz99"),
    ] {
        let keys = "needs = fen\nuci.turned = black";
        let mut marker = start_with("uci", &format!("script:bestmove {said}"), keys);
        for (position, expected) in [(&black, turned), (&white, said), (&black, turned)] {
            marker.send(position);
            marker.send("go movetime 500");
            assert_eq!(marker.turn(), format!("bestmove {expected}"), "{said}");
        }
    }
}

#[test]
fn turning_goes_by_the_side_to_move_after_the_moves_too() {
    let mut marker = start_with("uci", "script:bestmove d2d4", "uci.turned = white");
    for (position, expected) in [
        ("position startpos", "e7e5"),
        ("position startpos moves e2e4", "d2d4"),
    ] {
        marker.send(position);
        marker.send("go movetime 500");
        assert_eq!(marker.turn(), format!("bestmove {expected}"));
    }
}

/// A NUL, as after the `a1a1` of 4ku, or a bell does not show on a screen.
#[test]
fn characters_that_a_screen_does_not_show_are_not_read() {
    for (kind, before) in [
        ("uci", "bestmove "),
        ("xboard2", "move "),
        ("typed", "My answer: "),
    ] {
        let script = format!("script:I declare\\0 checkmate|{before}a1\\0a1\\a\\0");
        let mut marker = start(kind, &script);
        ask(&mut marker);
        assert_eq!(
            marker.turn(),
            "bestmove a1a1",
            "{kind}: {:#?}",
            marker.tail()
        );
        assert!(marker.has("info string ruling checkmate"), "{kind}");
        // The record still shows what was sent.
        let raw = format!("info string raw {before}a1\0a1\u{7}\0");
        assert!(marker.has(&raw), "{kind}: {:#?}", marker.tail());
        marker.quit();

        let script = format!("script:{before}a1a1\\0");
        let mut marker = start_with(kind, &script, "sign.resign = a1a1");
        ask(&mut marker);
        assert_eq!(
            marker.turn(),
            "bestmove (none)",
            "{kind}: {:#?}",
            marker.tail()
        );
        assert!(marker.has("info string ruling resign"), "{kind}");
        marker.quit();
    }
}

/// The cycle limit of our emulator is only our time limit, so the engine is too
/// slow: it has not answered when `stop` comes. It did not stop.
#[test]
fn the_limit_of_our_emulator_is_no_answer_and_no_stop() {
    let ours = [
        "emulator: no key was asked for in 40000000000 cycles; the program is at $431C",
        "emulator: no input was asked for in 20000000000 cycles",
    ];
    for kind in ["typed", "rows", "cells"] {
        for message in ours {
            let mut marker = start(kind, &format!("script:{message}|exit"));
            ask(&mut marker);
            assert_eq!(marker.find(&ENDS, 2), None, "{kind}: {:#?}", marker.tail());
            marker.send("stop");
            assert_eq!(marker.turn(), "bestmove", "{kind}: {:#?}", marker.tail());
            // The next turn starts a fresh engine.
            marker.send("ucinewgame");
            ask(&mut marker);
            assert_eq!(marker.find(&ENDS, 2), None, "{kind}: {:#?}", marker.tail());
            marker.quit();
        }
    }
}
