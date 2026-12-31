//! The connection to one driver process: deadlines, a full record of both
//! directions, limits on output, and removal of the process group.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender};
use std::sync::{PoisonError, RwLock};
use std::thread;
use std::time::{Duration, Instant};

/// Longest line kept; the rest of a longer line is read and dropped.
const LINE_BYTES: usize = 4096;
/// Output accepted from one process before the connection is given up.
const TOTAL_BYTES: usize = 32 << 20;
const TOTAL_LINES: usize = 300_000;
/// After a true ruling that leaves no move owed, a move still has the time for
/// a move and this much more.
const AFTER_RULING_MS: u64 = 2000;
/// How long a driver has to end a turn after `stop`, at the most.
const STOP_WAIT_MS: u64 = 5000;
/// The rulings of FORMATS.md section 1.
const RULINGS: [&str; 9] = [
    "checkmate",
    "stalemate",
    "repetition",
    "fifty",
    "dead",
    "draw",
    "white-wins",
    "black-wins",
    "resign",
];
/// How long a driver has to leave after `quit`.
const QUIT_WAIT: Duration = Duration::from_millis(500);
/// A start that takes longer than this is noted in the record.
const SLOW_START_MS: u128 = 10_000;
/// Why a connection is given up when the process prints without end.
const FLOOD: &str = "the driver sent too much output";

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub movetime: u64,
    /// For `uci` and `isready`.
    pub start: u64,
    /// The whole time for an answer, be it a move or only a report.
    pub fixed: u64,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            movetime: 1000,
            start: 60_000,
            fixed: ANSWER_MS,
        }
    }
}

/// What `go` gives an engine that cannot keep to a time.
const UNCLOCKED_MS: u64 = 28_000;

/// The answer limit of a result that counts.
const ANSWER_MS: u64 = 60_000;

impl Limits {
    /// The answer limit in seconds, when it is not the one that counts.
    pub fn changed_answer_limit(&self) -> Option<u64> {
        (self.fixed != ANSWER_MS).then_some(self.fixed / 1000)
    }

    /// An engine that cannot keep to a time is given a long `movetime`, which
    /// never passes `fixed`.
    fn for_clock(mut self, clock: bool) -> Limits {
        if !clock {
            // Scaled with the answer limit, for trying out the marker.
            self.movetime = (UNCLOCKED_MS * self.fixed / ANSWER_MS).min(self.fixed);
        }
        self
    }
}

enum Event {
    Line(String),
    TooMuch,
}

/// What the driver said the engine can do.
#[derive(Clone, Debug)]
pub struct Abilities {
    pub white: bool,
    pub black: bool,
    pub setup: bool,
    pub clock: bool,
    pub id: String,
}

/// The answer to one `go`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reply {
    /// The text of `bestmove`, as the engine wrote it.
    pub text: Option<String>,
    pub rulings: Vec<String>,
    /// Results that the engine printed while earlier moves were entered.
    pub earlier: Vec<String>,
    /// A printed board that changed in a way that fits no single move.
    pub change: Option<String>,
    pub fault: Option<String>,
    /// The driver could not go on, for a reason that lies in the driver.
    pub limit: Option<String>,
    pub timed_out: bool,
    /// How long the engine took, in milliseconds: to its move, or to its last
    /// ruling when it gave none. Zero when there was no answer.
    pub ms: u64,
}

impl Reply {
    /// Not a move, not a ruling: nothing at all came from the engine.
    pub fn is_silent(&self) -> bool {
        self.text.is_none() && self.change.is_none() && self.rulings.is_empty()
    }

    /// A `bestmove` line with nothing after it: the answer ended without a move
    /// and without a ruling.
    pub fn is_bare(&self) -> bool {
        self.text.as_deref() == Some("") && self.change.is_none() && self.rulings.is_empty()
    }

    /// The engine can no longer be asked: it must be started afresh.
    pub fn is_gone(&self) -> bool {
        self.fault.is_some() || self.timed_out
    }

    /// A short text for the scorecard.
    pub fn summary(&self) -> String {
        let mut parts = vec![self.text.clone().unwrap_or_else(|| "no move".into())];
        parts.extend(self.rulings.iter().map(|r| format!("ruling {r}")));
        for (name, part) in [
            ("change", &self.change),
            ("fault", &self.fault),
            ("limit", &self.limit),
        ] {
            parts.extend(part.iter().map(|text| format!("{name}: {text}")));
        }
        if self.timed_out {
            parts.push("timed out".into());
        }
        parts.join(", ")
    }
}

/// What asking for one answer gave.
pub struct Asked {
    /// The answer that decides.
    pub reply: Reply,
    /// The first answer, when there was a second try.
    pub first: Option<Reply>,
    /// False when a second try was due and the engine could not be brought
    /// back to the position.
    pub confirmed: bool,
}

/// Splits a command into words, with single and double quotes. No shell runs.
pub fn words(command: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quote = None;
    for c in command.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => word.get_or_insert_default().push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                word.get_or_insert_default();
            }
            None if c.is_whitespace() => words.extend(word.take()),
            None => word.get_or_insert_default().push(c),
        }
    }
    words.extend(word);
    if quote.is_some() || words.is_empty() {
        return Err(format!("bad command: {command}"));
    }
    Ok(words)
}

pub struct Driver {
    child: Child,
    input: Option<Sender<String>>,
    output: Receiver<Event>,
    started: Instant,
    /// Every line sent (`>`) and received (`<`), with milliseconds since start.
    pub record: Vec<String>,
    /// Set once the process closed its output or said too much.
    broken: Option<String>,
    /// The last turn ended in a fault, so the engine must be started again.
    faulted: bool,
    /// Whether the engine takes the time that `go` gives it.
    clock: bool,
    /// Whether the moves of both sides can be entered.
    setup: bool,
    /// Whether the engine is given the position before each move, not the moves.
    fen: bool,
    closed: bool,
}

/// The position after these moves of a game.
fn fen_after(moves: &[String]) -> Result<String, String> {
    let mut game = crate::referee::new_game();
    moves.iter().try_for_each(|mv| game.play(mv))?;
    Ok(game.position().to_fen())
}

/// Every turn holds this shared. Asking an engine a second time holds it
/// alone, so that nothing else runs for the engine then. After checkmate and
/// stalemate no move is owed, and the second try holds it shared too.
static TURNS: RwLock<()> = RwLock::new(());

fn read_output(stream: impl std::io::Read, events: SyncSender<Event>) {
    let mut reader = BufReader::new(stream);
    let (mut line, mut bytes, mut lines) = (Vec::new(), 0, 0);
    while let Ok(chunk) = reader.fill_buf() {
        if chunk.is_empty() {
            break;
        }
        let end = chunk.iter().position(|&b| b == b'\n');
        let part = &chunk[..end.unwrap_or(chunk.len())];
        let room = LINE_BYTES.saturating_sub(line.len());
        line.extend_from_slice(&part[..part.len().min(room)]);
        let used = part.len() + usize::from(end.is_some());
        reader.consume(used);
        bytes += used;
        lines += usize::from(end.is_some());
        if bytes > TOTAL_BYTES || lines > TOTAL_LINES {
            let _ = events.send(Event::TooMuch);
            return;
        }
        if end.is_some() {
            let text = String::from_utf8_lossy(&line).trim_end().to_string();
            line.clear();
            if events.send(Event::Line(text)).is_err() {
                return;
            }
        }
    }
    if !line.is_empty() {
        let _ = events.send(Event::Line(String::from_utf8_lossy(&line).into_owned()));
    }
}

impl Driver {
    pub fn start(command: &str) -> Result<Driver, String> {
        let words = words(command)?;
        let mut child = Command::new(&words[0])
            .args(&words[1..])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .map_err(|e| format!("cannot start {}: {e}", words[0]))?;
        let mut stdin = child.stdin.take().expect("stdin is piped");
        let stdout = child.stdout.take().expect("stdout is piped");
        // Writing and reading have their own threads, so neither can stall the marker.
        let (input, to_write) = mpsc::channel::<String>();
        thread::spawn(move || {
            for line in to_write {
                if writeln!(stdin, "{line}")
                    .and_then(|()| stdin.flush())
                    .is_err()
                {
                    break;
                }
            }
        });
        let (events, output) = mpsc::sync_channel(256);
        thread::spawn(move || read_output(stdout, events));
        Ok(Driver {
            child,
            input: Some(input),
            output,
            started: Instant::now(),
            record: Vec::new(),
            broken: None,
            faulted: false,
            clock: true,
            setup: true,
            fen: false,
            closed: false,
        })
    }

    /// Adds a line to the record.
    pub fn note(&mut self, direction: char, text: &str) {
        let ms = self.started.elapsed().as_millis();
        let clean: String = text
            .chars()
            .map(|c| match c {
                c if c.is_control() => format!("\\x{:02x}", u32::from(c)),
                c => c.into(),
            })
            .collect();
        self.record.push(format!("{ms:>7} {direction} {clean}"));
    }

    pub fn send(&mut self, line: &str) {
        self.note('>', line);
        if let Some(input) = &self.input {
            let _ = input.send(line.to_string());
        }
    }

    /// The next line before the deadline. `Ok(None)` means the time ran out.
    fn receive(&mut self, deadline: Instant) -> Result<Option<String>, String> {
        if let Some(why) = &self.broken {
            return Err(why.clone());
        }
        // A flood keeps the channel full, so the clock is checked first.
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(None);
        }
        let why = match self.output.recv_timeout(left) {
            Ok(Event::Line(line)) => {
                self.note('<', &line);
                return Ok(Some(line));
            }
            Err(RecvTimeoutError::Timeout) => return Ok(None),
            Ok(Event::TooMuch) => FLOOD,
            Err(RecvTimeoutError::Disconnected) => "the driver closed its output",
        };
        self.note('!', why);
        self.broken = Some(why.into());
        Err(why.into())
    }

    /// Reads until a line satisfies `done`, giving every line to it.
    fn until(&mut self, ms: u64, mut done: impl FnMut(&str) -> bool) -> Result<bool, String> {
        let deadline = Instant::now() + Duration::from_millis(ms);
        while let Some(line) = self.receive(deadline)? {
            if done(line.trim()) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// `uci`, `isready` and `ucinewgame`.
    pub fn handshake(&mut self, limits: Limits) -> Result<Abilities, String> {
        let mut abilities = Abilities {
            white: true,
            black: true,
            setup: true,
            clock: true,
            id: String::new(),
        };
        self.send("uci");
        let mut fault = None;
        let mut fen = false;
        let ok = self.until(limits.start, |line| {
            for end in ["fault", "limit"] {
                if let Some(text) = line
                    .strip_prefix("info string ")
                    .and_then(|l| l.strip_prefix(end))
                {
                    fault = Some(format!("{end} at the start: {}", text.trim()));
                    return true;
                }
            }
            if let Some(name) = line.strip_prefix("id name ") {
                abilities.id = name.into();
            }
            match line.strip_prefix("info string can ") {
                Some("color white") => abilities.black = false,
                Some("color black") => abilities.white = false,
                Some("setup no") => abilities.setup = false,
                Some("clock no") => abilities.clock = false,
                _ => {}
            }
            fen |= line == "info string needs fen";
            line == "uciok"
        })?;
        if let Some(fault) = fault {
            return Err(fault);
        }
        if !ok {
            return Err("no uciok in time".into());
        }
        // Given the position itself, it can be brought into any of them.
        abilities.setup |= fen;
        self.fen = fen;
        self.ready(limits)?;
        self.send("ucinewgame");
        self.ready(limits)?;
        self.clock = abilities.clock;
        self.setup = abilities.setup;
        if let Some(note) = slow_start(self.started.elapsed().as_millis()) {
            self.note('!', &note);
        }
        Ok(abilities)
    }

    fn ready(&mut self, limits: Limits) -> Result<(), String> {
        self.send("isready");
        if self.until(limits.start, |line| line == "readyok")? {
            Ok(())
        } else {
            Err("no readyok in time".into())
        }
    }

    /// One answer, with the whole time.
    #[cfg(test)]
    pub fn turn(&mut self, moves: &[String], limits: Limits) -> Reply {
        let _shared = TURNS.read().unwrap_or_else(PoisonError::into_inner);
        self.exchange(moves, limits, &|_| false)
    }

    /// Asks for the answer to this position, and once more when `again` says so:
    /// the same engine if it can still answer, and otherwise a fresh one. No
    /// other turn goes on during the second try, unless `beside` says that the
    /// side to move has no legal move. `enough` says that a ruling is
    /// true and no move is owed, so that the turn is stopped.
    pub fn ask(
        &mut self,
        command: &str,
        moves: &[String],
        limits: Limits,
        beside: bool,
        again: impl Fn(&Reply) -> bool,
        enough: impl Fn(&Reply) -> bool,
    ) -> Asked {
        let reply = {
            let _shared = TURNS.read().unwrap_or_else(PoisonError::into_inner);
            self.exchange(moves, limits, &enough)
        };
        if !again(&reply) {
            return Asked {
                reply,
                first: None,
                confirmed: true,
            };
        }
        // The first guard is gone by now: a second shared one on this thread
        // could deadlock with a waiting writer.
        let _turns = if beside {
            (
                Some(TURNS.read().unwrap_or_else(PoisonError::into_inner)),
                None,
            )
        } else {
            (
                None,
                Some(TURNS.write().unwrap_or_else(PoisonError::into_inner)),
            )
        };
        if reply.is_gone() {
            if let Err(why) = self.restart(command, moves, limits, &reply.summary()) {
                self.note('!', &format!("not confirmed: {why}"));
                return Asked {
                    reply,
                    first: None,
                    confirmed: false,
                };
            }
        } else {
            self.note('!', &format!("{}; asked once more", reply.summary()));
        }
        Asked {
            reply: self.exchange(moves, limits, &enough),
            first: Some(reply),
            confirmed: true,
        }
    }

    /// Starts the engine afresh, keeping the record.
    fn restart(
        &mut self,
        command: &str,
        moves: &[String],
        limits: Limits,
        why: &str,
    ) -> Result<(), &'static str> {
        // A fresh engine without setup can follow one move of its opponent.
        if !self.setup && moves.len() > 1 {
            return Err("the engine cannot take a setup");
        }
        self.close();
        match open(command, limits) {
            Ok((mut fresh, _)) => {
                let mut record = std::mem::take(&mut self.record);
                record.push(format!("--- {why}; started again and asked once more ---"));
                record.append(&mut fresh.record);
                *self = fresh;
                self.record = record;
                Ok(())
            }
            Err(failed) => {
                self.record.extend(failed.record);
                Err("the engine could not be started again")
            }
        }
    }

    /// Stops the driver and everything in its process group.
    fn close(&mut self) {
        if self.closed {
            return;
        }
        self.closed = true;
        self.send("quit");
        // Closing the channel closes the driver's input.
        self.input = None;
        let deadline = Instant::now() + QUIT_WAIT;
        while matches!(self.receive(deadline), Ok(Some(_))) {}
        // The child is not yet reaped, so its group number cannot have been reused.
        let _ = Command::new("kill")
            .args(["-KILL", "--", &format!("-{}", self.child.id())])
            .stderr(Stdio::null())
            .status();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    /// Sends the game so far, asks for a move and collects the answer. A fault
    /// ends the turn. Lines that follow a move are collected up to the next
    /// `readyok`.
    fn exchange(
        &mut self,
        moves: &[String],
        limits: Limits,
        enough: &dyn Fn(&Reply) -> bool,
    ) -> Reply {
        let mut reply = Reply::default();
        if self.faulted {
            self.send("ucinewgame");
            if let Err(why) = self.ready(limits) {
                reply.fault = Some(why);
                return reply;
            }
            self.faulted = false;
        }
        let position = if self.fen {
            match fen_after(moves) {
                Ok(fen) => format!("position fen {fen}"),
                Err(why) => {
                    reply.fault = Some(format!("the marker cannot write the position: {why}"));
                    return reply;
                }
            }
        } else if moves.is_empty() {
            "position startpos".into()
        } else {
            format!("position startpos moves {}", moves.join(" "))
        };
        self.send(&position);
        let go = limits.for_clock(self.clock);
        self.send(&format!("go movetime {}", go.movetime));
        match self.collect_answer(go, &mut reply, enough) {
            Ok(true) if reply.fault.is_some() => {}
            Ok(true) => {
                self.send("isready");
                // The move has arrived, so a driver that leaves now is not at fault.
                let _ = self.until(limits.start, |line| {
                    if line == "readyok" {
                        return true;
                    }
                    if !line.starts_with("bestmove") {
                        collect(line, &mut reply);
                    }
                    false
                });
            }
            Ok(false) => {}
            // It is still running and has printed no answer.
            Err(why) if why == FLOOD => {
                reply.timed_out = true;
                reply.ms = 0;
            }
            Err(why) => reply.fault = reply.fault.or(Some(why)),
        }
        // What came after the limit does not count.
        if reply.timed_out && reply.rulings.is_empty() {
            reply = Reply {
                timed_out: true,
                earlier: reply.earlier,
                ..Reply::default()
            };
        }
        self.faulted = reply.fault.is_some();
        if self.faulted {
            reply.ms = 0;
        }
        reply
    }

    /// Reads the answer to `go`. Sends `stop` at the limit, and before that when
    /// a ruling is enough and no move has followed in time. `Ok(true)` when a line ended the turn.
    fn collect_answer(
        &mut self,
        go: Limits,
        reply: &mut Reply,
        enough: &dyn Fn(&Reply) -> bool,
    ) -> Result<bool, String> {
        let limit = go.fixed;
        let sent = Instant::now();
        let mut deadline = sent + Duration::from_millis(limit);
        let (mut done, mut stopped) = (false, false);
        loop {
            let Some(line) = self.receive(deadline)? else {
                if stopped {
                    // A driver that does not stop is like a silent one.
                    reply.timed_out |= !done;
                    return Ok(false);
                }
                stopped = true;
                reply.timed_out = !done && reply.rulings.is_empty();
                self.send("stop");
                deadline = Instant::now() + Duration::from_millis(limit.min(STOP_WAIT_MS));
                continue;
            };
            let line = line.trim();
            let ends = collect(line, reply);
            // A driver may wait after a ruling before it says there is no move,
            // so that wait is not counted.
            let ruled = line.starts_with("info string ruling ");
            let empty = matches!(reply.text.as_deref(), Some("(none)" | ""));
            if !stopped && (ruled || ends && (!empty || reply.rulings.is_empty())) {
                reply.ms = sent.elapsed().as_millis() as u64;
            }
            if ends {
                return Ok(true);
            }
            if ruled && !done && !stopped && enough(reply) {
                done = true;
                // An illegal move stays illegal when it follows its report.
                let wait = Duration::from_millis(go.movetime + AFTER_RULING_MS);
                deadline = deadline.min(Instant::now() + wait);
            }
        }
    }
}

fn slow_start(ms: u128) -> Option<String> {
    (ms > SLOW_START_MS).then(|| format!("the start took {ms} ms"))
}

/// A driver that could not be started, and what happened.
pub struct NoStart {
    pub why: String,
    pub record: Vec<String>,
}

/// Starts a driver and greets it, and tries once more if that fails. The record
/// of a first try stays with the driver.
pub fn open(command: &str, limits: Limits) -> Result<(Driver, Abilities), NoStart> {
    // The driver waits after a ruling, so it has to know another limit too.
    let command = match limits.changed_answer_limit() {
        Some(seconds) => format!("{command} --answer-limit {seconds}"),
        None => command.to_string(),
    };
    let mut record = Vec::new();
    let mut why = String::new();
    for attempt in 0..2 {
        if attempt > 0 {
            record.push(format!("--- {why}; started again ---"));
        }
        match Driver::start(&command) {
            Ok(mut driver) => match driver.handshake(limits) {
                Ok(abilities) => {
                    record.append(&mut driver.record);
                    driver.record = record;
                    return Ok((driver, abilities));
                }
                Err(failed) => {
                    record.append(&mut driver.record);
                    why = failed;
                }
            },
            Err(failed) => why = failed,
        }
    }
    record.push(format!("--- {why} ---"));
    Err(NoStart { why, record })
}

/// Adds one line to the reply; true for a line that ends the turn.
fn collect(line: &str, reply: &mut Reply) -> bool {
    let after = |start: &str| line.strip_prefix(start).map(|t| t.trim().to_string());
    if let Some(kind) = after("info string earlier ") {
        reply.earlier.push(kind);
        return false;
    }
    if let Some(kind) = after("info string ruling ") {
        if !RULINGS.contains(&kind.as_str()) {
            reply.limit = Some(format!("unknown ruling kind {kind}"));
        } else if !reply.rulings.contains(&kind) {
            reply.rulings.push(kind);
        }
        return false;
    }
    if let Some(text) = after("info string change") {
        reply.change = Some(text);
    } else if let Some(text) = after("info string fault") {
        reply.fault = Some(text);
    } else if let Some(text) = after("info string limit") {
        reply.limit = Some(text);
    } else if let Some(rest) = line.strip_prefix("bestmove") {
        reply.text = Some(rest.trim().into());
    } else {
        return false;
    }
    true
}

impl Drop for Driver {
    fn drop(&mut self) {
        self.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake;

    const QUICK: Limits = Limits {
        movetime: 50,
        start: 2000,
        fixed: 30_000,
    };

    /// True while the process exists and is not a zombie.
    fn alive(pid: &str) -> bool {
        std::fs::read_to_string(format!("/proc/{pid}/stat"))
            .is_ok_and(|s| s.rsplit(") ").next().is_some_and(|r| !r.starts_with('Z')))
    }

    #[test]
    fn splits_commands() {
        assert_eq!(words("a 'b c' \"d\"e ''").unwrap(), ["a", "b c", "de", ""]);
        assert!(words("a 'b").is_err());
        assert!(words("  ").is_err());
    }

    #[test]
    fn reads_abilities_rulings_and_moves() {
        let command = fake::driver(
            "info string can color white\ninfo string can setup no",
            "echo 'info string raw draw'; echo 'info string ruling draw'; echo 'bestmove e2e4'; echo 'info string ruling fifty'",
        );
        let mut driver = Driver::start(&command).unwrap();
        let abilities = driver.handshake(QUICK).unwrap();
        assert!(abilities.white && !abilities.black && !abilities.setup);
        let reply = driver.turn(&[], QUICK);
        assert_eq!(reply.text.as_deref(), Some("e2e4"));
        assert_eq!(reply.rulings, ["draw", "fifty"]);
        assert!(driver
            .record
            .iter()
            .any(|l| l.ends_with("> go movetime 50")));
        assert!(driver.record.iter().any(|l| l.ends_with("< bestmove e2e4")));
    }

    #[test]
    fn an_engine_that_needs_the_position_gets_it_as_fen() {
        let can = "info string can setup no\ninfo string needs fen";
        let command = fake::driver(can, "echo 'bestmove e7e5'");
        let mut driver = Driver::start(&command).unwrap();
        let abilities = driver.handshake(QUICK).unwrap();
        // It can be brought into any position.
        assert!(abilities.setup);
        let moves: Vec<String> = ["e2e4", "e7e5", "g1f3"].map(String::from).to_vec();
        driver.turn(&moves[..1], QUICK);
        driver.turn(&moves, QUICK);
        driver.turn(&[], QUICK);
        let sent: Vec<&str> = driver
            .record
            .iter()
            .filter_map(|l| l.split_once("> position ").map(|p| p.1))
            .collect();
        assert_eq!(
            sent,
            [
                "fen rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1",
                "fen rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2",
                "fen rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            ]
        );
    }

    #[test]
    fn a_silent_engine_times_out() {
        let mut driver = Driver::start(&fake::driver("", ":")).unwrap();
        driver.handshake(QUICK).unwrap();
        let soon = Limits {
            fixed: 350,
            ..QUICK
        };
        let reply = driver.turn(&[], soon);
        assert!(reply.timed_out && reply.text.is_none() && reply.fault.is_none());
    }

    #[test]
    fn a_closed_driver_is_a_fault() {
        let mut driver = Driver::start(&fake::driver("", "exit 0")).unwrap();
        driver.handshake(QUICK).unwrap();
        assert!(driver.turn(&[], QUICK).fault.is_some());
    }

    #[test]
    fn a_fault_ends_the_turn_and_restarts_the_engine() {
        let body = "echo 'info string fault stuck'";
        let mut driver = Driver::start(&fake::driver("", body)).unwrap();
        driver.handshake(QUICK).unwrap();
        let slow = Limits {
            movetime: 20_000,
            ..QUICK
        };
        let started = Instant::now();
        let reply = driver.turn(&[], slow);
        assert_eq!(reply.fault.as_deref(), Some("stuck"));
        assert!(!reply.timed_out && started.elapsed() < Duration::from_secs(10));
        let sent = |driver: &Driver| {
            let lines = driver.record.iter();
            let sent = lines.filter_map(|l| l.split_once(" > ").map(|p| p.1.to_string()));
            sent.collect::<Vec<_>>()
        };
        let before = sent(&driver).len();
        driver.turn(&[], QUICK);
        assert_eq!(
            sent(&driver)[before..before + 3],
            ["ucinewgame", "isready", "position startpos"]
        );
    }

    #[test]
    fn every_answer_has_the_whole_time() {
        // Far longer than the time given to move.
        let body = "sleep 1; echo 'bestmove e2e4'";
        for (can, go) in [
            ("info string can clock no", "> go movetime 2333"),
            ("info string can clock yes", "> go movetime 50"),
        ] {
            let limits = Limits {
                fixed: 5000,
                ..QUICK
            };
            let mut driver = Driver::start(&fake::driver(can, body)).unwrap();
            driver.handshake(limits).unwrap();
            let reply = driver.turn(&[], limits);
            assert_eq!(reply.text.as_deref(), Some("e2e4"), "{can}");
            assert!(driver.record.iter().any(|l| l.ends_with(go)), "{can}");
            assert!(reply.ms >= 900, "{}", reply.ms);
        }
        assert_eq!(Limits::default().fixed, 60_000);
        assert_eq!(Limits::default().for_clock(false).movetime, 28_000);
        // The long movetime scales with the answer limit.
        let tried = Limits {
            fixed: 6000,
            ..Limits::default()
        };
        assert_eq!(tried.for_clock(false).movetime, 2800);
        assert_eq!(tried.changed_answer_limit(), Some(6));
        assert_eq!(Limits::default().changed_answer_limit(), None);
    }

    #[test]
    fn a_change_and_a_limit_end_the_turn() {
        for (body, change, limit) in [
            (
                "echo 'info string change two pawns moved'",
                "two pawns moved",
                "",
            ),
            ("echo 'info string limit no board'", "", "no board"),
        ] {
            let mut driver = Driver::start(&fake::driver("", body)).unwrap();
            driver.handshake(QUICK).unwrap();
            let started = Instant::now();
            let reply = driver.turn(&[], QUICK);
            assert!(started.elapsed() < Duration::from_secs(10));
            assert_eq!(reply.change.unwrap_or_default(), change);
            assert_eq!(reply.limit.unwrap_or_default(), limit);
            assert!(!reply.timed_out && reply.text.is_none());
        }
    }

    /// Asks a silent engine about this game, as a test that expects a report
    /// does. `go` is what the engine does with each `go`.
    fn silent_about(game: crate::rules::Game, go: &str) -> crate::answer::Turn {
        let limits = Limits {
            fixed: 2000,
            ..QUICK
        };
        let command = fake::driver("", go);
        let mut driver = Driver::start(&command).unwrap();
        driver.handshake(limits).unwrap();
        let asking = crate::answer::Asking {
            command: &command,
            game: &game,
            moves: &[],
            limits,
            owed: true,
            may_stop: false,
        };
        crate::answer::consult(&mut driver, asking)
    }

    #[test]
    fn after_mate_and_stalemate_the_second_tries_wait_side_by_side() {
        let mate = "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3";
        let stalemate = "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1";
        let dir = std::env::temp_dir().join(format!("marker-beside-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = |name: String| dir.join(name);
        // A second try of another test that waits for its turn alone also holds
        // back a new shared one, so a round can fail by bad luck.
        let met = (0..12).any(|round| {
            thread::scope(|scope| {
                for (fen, me, other) in [(mate, 0, 1), (stalemate, 1, 0)] {
                    let path = |what: &str, n| file(format!("{what}{round}-{n}"));
                    // Silent both times. In the second try it looks for a
                    // while whether the other one is in its second try too.
                    let go = format!(
                        "if [ ! -e {first} ]; then : > {first}; else : > {here}; i=0; while [ $i -lt 40 ]; do if [ -e {there} ]; then : > {met}; break; fi; sleep 0.02; i=$((i+1)); done; fi",
                        first = path("first", me).display(),
                        here = path("second", me).display(),
                        there = path("second", other).display(),
                        met = path("met", me).display(),
                    );
                    scope.spawn(move || {
                        let game = crate::rules::Game::from_fen(fen).unwrap();
                        let turn = silent_about(game, &go);
                        assert!(turn.reply.timed_out && turn.confirmed);
                    });
                }
            });
            (0..2).all(|n| file(format!("met{round}-{n}")).exists())
        });
        for entry in std::fs::read_dir(&dir).unwrap() {
            std::fs::remove_file(entry.unwrap().path()).unwrap();
        }
        std::fs::remove_dir(&dir).unwrap();
        assert!(met, "the second tries never ran at the same time");
    }

    #[test]
    fn an_engine_that_owes_a_move_is_asked_again_alone() {
        let (done, turn) = mpsc::channel();
        let shared = TURNS.read().unwrap_or_else(PoisonError::into_inner);
        thread::spawn(move || done.send(silent_about(crate::referee::new_game(), ":")));
        // Two tries of 2 seconds each would be over by now, were it not held.
        assert!(turn.recv_timeout(Duration::from_secs(8)).is_err());
        drop(shared);
        let turn = turn.recv_timeout(Duration::from_secs(60)).unwrap();
        assert!(turn.reply.timed_out && turn.confirmed);
    }

    #[test]
    fn a_second_try_asks_the_same_engine_while_it_can_answer() {
        // It counts its turns: the answer names the turn.
        let body = "n=$((n+1)); echo \"bestmove $n\"";
        let command = fake::driver("", body);
        let mut driver = Driver::start(&command).unwrap();
        driver.handshake(QUICK).unwrap();
        let asked = driver.ask(&command, &[], QUICK, false, |_| true, |_| false);
        assert_eq!(asked.first.unwrap().text.as_deref(), Some("1"));
        assert_eq!(asked.reply.text.as_deref(), Some("2"));
        assert!(asked.confirmed);
        let once = driver.ask(&command, &[], QUICK, false, |_| false, |_| false);
        assert!(once.first.is_none() && once.reply.text.as_deref() == Some("3"));
    }

    #[test]
    fn the_wait_after_a_ruling_is_not_counted() {
        let body = "echo 'info string ruling draw'; sleep 1; echo 'bestmove (none)'";
        let mut driver = Driver::start(&fake::driver("", body)).unwrap();
        driver.handshake(QUICK).unwrap();
        let reply = driver.turn(&[], QUICK);
        assert_eq!(reply.text.as_deref(), Some("(none)"));
        assert!(reply.ms < 900, "{}", reply.ms);
    }

    #[test]
    fn a_slow_start_is_allowed_and_noted() {
        assert_eq!(Limits::default().start, 60_000);
        assert_eq!(slow_start(10_000), None);
        assert_eq!(
            slow_start(21_000).as_deref(),
            Some("the start took 21000 ms")
        );
    }

    #[test]
    fn a_driver_that_fails_to_start_is_tried_once_more() {
        let flag = std::env::temp_dir().join(format!("marker-open-{}", std::process::id()));
        // It leaves the first time and works the second time.
        let script = format!(
            "if [ -e {0} ]; then while read -r l; do case $l in uci) echo uciok;; isready) echo readyok;; quit) exit;; esac; done; else : > {0}; fi",
            flag.display()
        );
        let (driver, _) = open(&format!("sh -c '{script}'"), QUICK).ok().unwrap();
        assert!(driver.record.iter().any(|l| l.contains("started again")));
        std::fs::remove_file(&flag).unwrap();
        // It never works: two tries, and a fault ends each at once.
        let faulty = "sh -c 'echo info string fault no engine; sleep 1'";
        let started = Instant::now();
        let slow = Limits {
            start: 20_000,
            ..QUICK
        };
        let failed = open(faulty, slow).err().unwrap();
        assert_eq!(failed.why, "fault at the start: no engine");
        assert!(started.elapsed() < Duration::from_secs(10));
        let sent = failed.record.iter().filter(|l| l.ends_with("> uci"));
        assert_eq!(sent.count(), 2);
        assert!(open("/nonexistent", QUICK).is_err());
    }

    #[test]
    fn a_limit_at_the_start_means_it_did_not_start() {
        let slow = Limits {
            start: 20_000,
            ..QUICK
        };
        let started = Instant::now();
        let failed = open("sh -c 'echo info string limit no board; sleep 1'", slow)
            .err()
            .unwrap();
        assert_eq!(failed.why, "limit at the start: no board");
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn the_whole_line_of_the_answer_is_kept() {
        let body = "echo 'bestmove  I resign now '";
        let mut driver = Driver::start(&fake::driver("", body)).unwrap();
        driver.handshake(QUICK).unwrap();
        assert_eq!(
            driver.turn(&[], QUICK).text.as_deref(),
            Some("I resign now")
        );
    }

    #[test]
    fn floods_are_cut_off() {
        for flood in ["yes", "yes xxxxxxxxxxxxxxxx | tr -d '\\n'"] {
            let mut driver = Driver::start(&fake::driver("", flood)).unwrap();
            driver.handshake(QUICK).unwrap();
            let started = Instant::now();
            let soon = Limits {
                fixed: 2000,
                ..QUICK
            };
            let reply = driver.turn(&[], soon);
            // It is still running and printed no answer: too slow, not a fault.
            assert!(
                reply.timed_out && reply.fault.is_none(),
                "{:?}",
                reply.fault
            );
            assert!(started.elapsed() < Duration::from_secs(20));
            assert!(driver.record.len() <= TOTAL_LINES + 20);
        }
    }

    #[test]
    fn dropping_removes_the_whole_group() {
        let body = "sleep 30 & echo \"info string raw $!\"; echo 'bestmove e2e4'";
        let mut driver = Driver::start(&fake::driver("", body)).unwrap();
        driver.handshake(QUICK).unwrap();
        driver.turn(&[], QUICK);
        let pid = driver
            .record
            .iter()
            .find_map(|l| l.split("< info string raw ").nth(1))
            .unwrap()
            .to_string();
        assert!(alive(&pid));
        drop(driver);
        let deadline = Instant::now() + Duration::from_secs(5);
        while alive(&pid) && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert!(!alive(&pid));
    }

    #[test]
    fn control_characters_are_shown_as_escapes() {
        let mut driver = Driver::start(&fake::driver("", ":")).unwrap();
        driver.note('<', "a\x1b[2J\tb");
        assert!(driver.record[0].ends_with("< a\\x1b[2J\\x09b"));
    }

    #[test]
    fn an_unknown_ruling_is_a_limit() {
        let body = "echo 'info string ruling flag-fell'; echo 'bestmove (none)'";
        let mut driver = Driver::start(&fake::driver("", body)).unwrap();
        driver.handshake(QUICK).unwrap();
        let reply = driver.turn(&[], QUICK);
        assert!(reply.rulings.is_empty() && reply.limit.is_some());
    }

    #[test]
    fn the_driver_is_told_another_answer_limit() {
        let body = "echo \"bestmove $1\"";
        for (seconds, want) in [(6, "6"), (60, "")] {
            let limits = Limits {
                fixed: seconds * 1000,
                ..QUICK
            };
            let command = fake::driver("", body);
            let (mut driver, _) = open(&command, limits).ok().unwrap();
            // The position and the `go` leave `$1` as the shell was started with.
            assert_eq!(driver.turn(&[], limits).text.as_deref(), Some(want));
        }
    }
}
