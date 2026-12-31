//! The two pipes: lines from the marker and bytes from the engine.
//!
//! Every line that the engine prints passes through here, so it is forwarded
//! and checked against the word lists before any connection looks at it.

use std::collections::VecDeque;
use std::io::{self, BufRead, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

use crate::config::Config;
use crate::notation::Notation;
use crate::pattern;
use crate::runcopy::{self, RunCopy};

/// Limits on output between two marker commands.
const MAX_LINES: usize = 20_000;
const MAX_BYTES: usize = 4 << 20;
const MAX_LINE: usize = 64 << 10;
/// An engine that printed within this time is still flooding.
const FLOODING: Duration = Duration::from_secs(1);
/// An unfinished line is passed on after this much quiet.
const IDLE: Duration = Duration::from_millis(200);
/// How our emulators begin the last line when they reach their cycle limit.
const OUT_OF_TIME: [&str; 2] = [
    "emulator: no key was asked for in ",
    "emulator: no input was asked for in ",
];

enum Event {
    Marker(String),
    MarkerEnd,
    Bytes(u64, Vec<u8>),
    End(u64),
}

/// Why a turn stopped early.
#[derive(Debug)]
pub enum Stop {
    Quit,
    NewGame,
    /// The engine stopped: it crashed, closed or refused a legal move.
    Fault(String),
    /// Something that lies in the driver. It never counts against the engine.
    Limit(String),
    /// A printed board changed in a way that fits no single move.
    Change(String),
}

pub enum Got {
    Line(String),
    Quiet,
    Exit,
}

struct Engine {
    child: Child,
    input: Sender<Vec<u8>>,
    ended: bool,
    /// The last line said that our own time limit for it is reached. It is then
    /// taken as one that never answers, not as one that stopped.
    out_of_time: bool,
    /// The folder it runs in, removed after the process has been stopped.
    _folder: RunCopy,
}

/// Whether a line carries a score: UCI `info ... score`, or the four numbers
/// that start a line of XBoard thinking output.
fn has_score(line: &str) -> bool {
    let mut words = line.split_whitespace();
    let first = words.next().unwrap_or("");
    if first == "info" {
        return words.next() != Some("string") && line.split_whitespace().any(|w| w == "score");
    }
    let number = |w: &str| w.trim_end_matches(['.', '&']).parse::<i64>().is_ok();
    number(first) && words.take(3).filter(|w| number(w)).count() == 3
}

/// The fault of an engine that did not take a move.
pub fn refused(mv: Option<&str>) -> Stop {
    Stop::Fault(mv.map_or("refused".into(), |mv| format!("refused {mv}")))
}

/// How many letters and digits are left of a text without its brackets.
fn without_brackets(text: &str) -> usize {
    let mut depth = 0_i32;
    text.chars()
        .filter(|&c| {
            depth += i32::from(matches!(c, '(' | '[' | '{'));
            depth -= i32::from(matches!(c, ')' | ']' | '}'));
            depth == 0 && c.is_alphanumeric()
        })
        .count()
}

/// Writes one line to the marker.
pub fn say(parts: &[&[u8]]) {
    let mut out = io::stdout().lock();
    let written = parts
        .iter()
        .try_for_each(|p| out.write_all(p))
        .and_then(|()| out.write_all(b"\n"))
        .and_then(|()| out.flush());
    if written.is_err() {
        // The marker is gone, so there is nobody left to serve.
        runcopy::remove_all();
        std::process::exit(1);
    }
}

pub fn line(text: &str) {
    say(&[text.as_bytes()]);
}

/// Writes the line that ends a turn without a move.
pub fn stopped(stop: &Stop) {
    let (kind, reason) = match stop {
        Stop::Fault(reason) => ("fault", reason),
        Stop::Limit(reason) => ("limit", reason),
        Stop::Change(reason) => ("change", reason),
        Stop::Quit | Stop::NewGame => return,
    };
    line(&format!("info string {kind} {reason}"));
}

pub fn ruling(kind: &str) {
    say(&[b"info string ruling ", kind.as_bytes()]);
}

pub struct Link {
    events: Receiver<Event>,
    sender: SyncSender<Event>,
    pub queue: VecDeque<String>,
    engine: Option<Engine>,
    generation: u64,
    pending: Vec<u8>,
    /// The next newline only ends a line that was already passed on.
    skip_newline: bool,
    lines: usize,
    bytes: usize,
    /// The limits are passed: the other lines of this command are not shown.
    dropping: bool,
    /// The rulings that were shown since then.
    dropped_rulings: Vec<String>,
    /// The limits were passed and the engine has not answered since.
    pub flooded: bool,
    /// Earlier moves are being entered: what the engine prints is only shown.
    replaying: bool,
    /// The rest of a line that was too long is thrown away.
    overlong: bool,
    last_output: Instant,
    words: Vec<(String, String)>,
    scores: Vec<(String, String)>,
    pub notation: Notation,
    /// The kind of the last score of this answer, if it stands for a result.
    pub score: Option<String>,
    /// A ruling was printed since this was last cleared.
    pub ruled: bool,
    /// Lines that mean the engine did not take a move.
    pub refusals: Vec<String>,
    /// Such a line was printed, until a turn reports it: the move it is about,
    /// if that is known.
    refused: Option<Option<String>>,
    /// The moves entered for this position, as the marker sent them and as the
    /// engine got them.
    entered: Vec<(String, String)>,
    /// How many of them the engine has shown that it took.
    taken: usize,
    /// Whether an `Illegal move` line is a refusal, and whether nothing but
    /// moves was sent since the last one.
    pub illegal: bool,
    only_moves: bool,
    /// The last score that no setting names.
    pub unnamed: Option<String>,
    /// A `go` is running, and `stop` came for it.
    pub going: bool,
    pub halted: bool,
    /// Lines from the engine are themselves driver messages.
    wrapped: bool,
    /// Return as soon as a marker command arrives.
    idle: bool,
    /// A new game may give up what is being waited for.
    pub in_turn: bool,
}

impl Link {
    pub fn new(config: &Config, wrapped: bool) -> Link {
        let (sender, events) = mpsc::sync_channel(64);
        let marker = sender.clone();
        thread::spawn(move || {
            for text in io::stdin().lock().lines() {
                let Ok(text) = text else { break };
                if marker.send(Event::Marker(text.trim().to_string())).is_err() {
                    return;
                }
            }
            let _ = marker.send(Event::MarkerEnd);
        });
        Link {
            events,
            sender,
            queue: VecDeque::new(),
            engine: None,
            generation: 0,
            pending: Vec::new(),
            skip_newline: false,
            lines: 0,
            bytes: 0,
            dropping: false,
            dropped_rulings: Vec::new(),
            flooded: false,
            replaying: false,
            overlong: false,
            last_output: Instant::now(),
            words: config.patterns("say."),
            scores: config.patterns("score."),
            notation: Notation::from(config),
            score: None,
            ruled: false,
            refusals: Vec::new(),
            refused: None,
            entered: Vec::new(),
            taken: 0,
            illegal: false,
            only_moves: false,
            unnamed: None,
            going: false,
            halted: false,
            wrapped,
            idle: false,
            in_turn: false,
        }
    }

    pub fn running(&self) -> bool {
        self.engine.as_ref().is_some_and(|e| !e.ended)
    }

    pub fn start(&mut self, launch: Result<(Command, RunCopy), String>) -> Result<(), Stop> {
        self.kill();
        let (mut command, folder) = launch.map_err(Stop::Limit)?;
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| Stop::Limit(format!("could not start the engine: {e}")))?;
        let (Some(mut to), Some(mut from)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(Stop::Limit("could not open the engine's pipes".into()));
        };
        let (input, typed) = mpsc::channel::<Vec<u8>>();
        thread::spawn(move || {
            for data in typed {
                if to.write_all(&data).and_then(|()| to.flush()).is_err() {
                    break;
                }
            }
        });
        let (events, generation) = (self.sender.clone(), self.generation);
        thread::spawn(move || {
            let mut buffer = [0; 4096];
            loop {
                match from.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let data = buffer[..n].to_vec();
                        if events.send(Event::Bytes(generation, data)).is_err() {
                            return;
                        }
                    }
                }
            }
            let _ = events.send(Event::End(generation));
        });
        self.engine = Some(Engine {
            child,
            input,
            ended: false,
            out_of_time: false,
            _folder: folder,
        });
        Ok(())
    }

    pub fn kill(&mut self) {
        if let Some(mut engine) = self.engine.take() {
            let _ = engine.child.kill();
            let _ = engine.child.wait();
        }
        // Output that is still on its way belongs to the old process.
        self.generation += 1;
        self.refused = None;
        self.pending.clear();
        self.skip_newline = false;
        self.flooded = false;
        self.overlong = false;
        self.replaying = false;
    }

    /// Asks the engine to leave, waits briefly, then stops it.
    pub fn close(&mut self, goodbye: Option<&str>) {
        if let (Some(text), true) = (goodbye, self.running()) {
            let _ = self.send(text);
            let end = Instant::now() + Duration::from_millis(300);
            while Instant::now() < end {
                match self.next(Some(end), &|_| false) {
                    Ok(Got::Line(_)) => {}
                    _ => break,
                }
            }
        }
        self.kill();
    }

    /// Sends a line that enters a move. `mv` is the marker's form of it and
    /// `written` the engine's.
    pub fn enter(&mut self, line: &str, mv: &str, written: &str) -> Result<(), Stop> {
        self.send(line)?;
        self.entered.push((mv.to_string(), written.to_string()));
        self.only_moves = true;
        Ok(())
    }

    /// The moves so far were taken in.
    pub fn taken(&mut self) {
        self.taken = self.entered.len();
    }

    pub fn forget_entered(&mut self) {
        self.entered.clear();
        self.taken = 0;
    }

    /// Whether a line refuses an entered move, and which one if it is known.
    fn refusal(&self, line: &str) -> Option<Option<String>> {
        let words: Vec<&str> = line.split(|c: char| !c.is_ascii_alphanumeric()).collect();
        let mut named: Vec<&String> = self
            .entered
            .iter()
            .filter(|(_, written)| words.contains(&written.as_str()))
            .map(|(mv, _)| mv)
            .collect();
        named.dedup();
        let illegal = line.strip_prefix("Illegal move").filter(|_| self.illegal);
        let refused = self.refusals.iter().any(|p| pattern::is(p, line))
            || illegal.is_some_and(|rest| {
                // It names a move that was sent, or nothing at all.
                !named.is_empty() || (self.only_moves && without_brackets(rest) == 0)
            });
        if !refused {
            return None;
        }
        if named.is_empty() {
            named = self.entered[self.taken..]
                .iter()
                .map(|(mv, _)| mv)
                .collect();
        }
        Some(match named.as_slice() {
            [mv] => Some((*mv).clone()),
            _ => None,
        })
    }

    pub fn send(&mut self, text: &str) -> Result<(), Stop> {
        self.only_moves = false;
        let stopped = || Stop::Fault("the engine stopped".into());
        let engine = self.engine.as_ref().filter(|e| !e.ended);
        let engine = engine.ok_or_else(stopped)?;
        if engine.out_of_time {
            // Nothing reads it, and silence is all that follows.
            return Ok(());
        }
        engine
            .input
            .send(format!("{text}\n").into_bytes())
            .map_err(|_| stopped())
    }

    /// Starts the output limits again.
    pub fn new_turn(&mut self) {
        self.lines = 0;
        self.bytes = 0;
        self.dropping = false;
    }

    /// From here on, lines are about an earlier position: no ruling and no
    /// score of theirs counts.
    pub fn start_replay(&mut self) {
        self.replaying = true;
        self.ruled = false;
    }

    pub fn end_replay(&mut self) {
        self.replaying = false;
        self.ruled = false;
        self.score = None;
        self.dropped_rulings.clear();
    }

    /// Stops showing lines. They are still read, so a move is not lost.
    fn drop_lines(&mut self) {
        self.flooded = true;
        if !std::mem::replace(&mut self.dropping, true) {
            self.dropped_rulings.clear();
            line(
                "info string raw [driver] too much output: other lines of this turn are not shown",
            );
        }
    }

    /// Whether the engine is still printing after it passed the limits.
    fn flooding(&self) -> bool {
        self.flooded && self.running() && self.last_output.elapsed() < FLOODING
    }

    /// Forwards one engine line and returns the text that connections read.
    fn publish(&mut self, data: &[u8]) -> Result<Option<String>, Stop> {
        self.lines += 1;
        if self.lines > MAX_LINES || self.bytes > MAX_BYTES {
            self.drop_lines();
        }
        let mut data = data;
        if self.wrapped {
            if let Some(inner) = data.strip_prefix(b"info string raw ") {
                data = inner;
            } else {
                // A message from the bridge itself, not from the engine.
                let text = String::from_utf8_lossy(data).into_owned();
                for (start, stop) in [
                    ("info string fault ", Stop::Fault as fn(String) -> Stop),
                    ("info string limit ", Stop::Limit),
                    ("info string change ", Stop::Change),
                ] {
                    if let Some(reason) = text.strip_prefix(start) {
                        return Err(stop(reason.to_string()));
                    }
                }
                let word = text.split_whitespace().next();
                if !matches!(word, Some("uciok" | "readyok" | "bestmove") | None) && !self.dropping
                {
                    if text.starts_with("info string note ") {
                        say(&[data]);
                    } else {
                        // Such as an error of the program that runs the bridge.
                        say(&[b"info string note ", data]);
                    }
                }
                return Ok(Some(text));
            }
        }
        // The raw line keeps every byte; what is read is what a screen shows.
        let text = pattern::shown(&String::from_utf8_lossy(data))
            .trim_end_matches('\r')
            .to_string();
        let clean = pattern::strip_ansi(&text);
        let clean = clean.trim();
        if let Some(engine) = self.engine.as_mut().filter(|_| !clean.is_empty()) {
            engine.out_of_time = OUT_OF_TIME.iter().any(|start| clean.starts_with(start));
        }
        let kind = self
            .words
            .iter()
            .find(|(_, words)| pattern::is(words, clean));
        // Past the limits, only the first line of each ruling is shown.
        let shown = !self.dropping || kind.is_some_and(|(k, _)| !self.dropped_rulings.contains(k));
        if shown {
            say(&[b"info string raw ", data]);
        }
        if let Some((k, _)) = kind {
            if shown {
                if self.replaying {
                    say(&[b"info string earlier ", k.as_bytes()]);
                } else {
                    ruling(k);
                }
                if self.dropping {
                    self.dropped_rulings.push(k.clone());
                }
            }
            self.ruled = true;
        }
        match self.scores.iter().find(|(_, s)| pattern::is(s, clean)) {
            _ if self.replaying => {}
            Some((kind, _)) => {
                self.score = Some(kind.clone());
                self.unnamed = None;
            }
            None if has_score(clean) => {
                self.score = None;
                self.unnamed = Some(clean.to_string());
            }
            None => {}
        }
        if let Some(found) = self.refusal(clean) {
            self.refused = Some(found);
        }
        if !self.wrapped {
            return Ok(Some(text));
        }
        // These are the engine's words, not a message of the bridge. An empty
        // line still wakes a turn that has to notice the ruling.
        Ok(kind.map(|_| String::new()))
    }

    /// Fails if the engine has said that it did not take a move.
    pub fn check_refused(&mut self) -> Result<(), Stop> {
        match self.refused.take() {
            Some(mv) => Err(refused(mv.as_deref())),
            None => Ok(()),
        }
    }

    pub fn forget_refusal(&mut self) {
        self.refused = None;
    }

    /// Takes the next whole line from the buffer.
    fn take_line(&mut self) -> Option<Vec<u8>> {
        let end = self.pending.iter().position(|&b| b == b'\n')?;
        let mut data: Vec<u8> = self.pending.drain(..=end).collect();
        data.pop();
        Some(data)
    }

    /// The next engine line. `partial` says whether an unfinished line is
    /// already complete enough to use. `Quiet` means the deadline passed.
    pub fn next(
        &mut self,
        deadline: Option<Instant>,
        partial: &dyn Fn(&str) -> bool,
    ) -> Result<Got, Stop> {
        loop {
            if self.in_turn {
                self.check_refused()?;
            }
            while let Some(data) = self.take_line() {
                if std::mem::take(&mut self.overlong) {
                    continue;
                }
                if std::mem::take(&mut self.skip_newline) && data.is_empty() {
                    continue;
                }
                let text = self.publish(&data)?;
                if self.in_turn {
                    self.check_refused()?;
                }
                if let Some(text) = text {
                    return Ok(Got::Line(text));
                }
            }
            if self.pending.len() > MAX_LINE {
                self.drop_lines();
                self.pending.clear();
                self.overlong = true;
            }
            if !self.pending.is_empty() && partial(&String::from_utf8_lossy(&self.pending)) {
                if let Some(text) = self.flush_partial()? {
                    return Ok(Got::Line(text));
                }
            }
            let now = Instant::now();
            let left = deadline.map(|d| d.saturating_duration_since(now));
            if left == Some(Duration::ZERO) {
                return Ok(Got::Quiet);
            }
            let idle = (!self.pending.is_empty()).then_some(IDLE);
            let wait = match (left, idle) {
                (Some(a), Some(b)) => a.min(b),
                (a, b) => a.or(b).unwrap_or(Duration::from_secs(3600)),
            };
            match self.events.recv_timeout(wait) {
                Ok(Event::Marker(text)) => match text.as_str() {
                    "quit" => {
                        return Err(Stop::Quit);
                    }
                    "ucinewgame" if self.in_turn => {
                        self.queue.push_back(text);
                        return Err(Stop::NewGame);
                    }
                    // It counts for the `go` that runs or is still to come.
                    "stop" => {
                        if self.going || self.queue.iter().any(|l| l.starts_with("go")) {
                            self.halted = true;
                            if self.going {
                                return Ok(Got::Quiet);
                            }
                        }
                    }
                    _ => {
                        // `go` belongs to the turn that `position` began.
                        let next_turn = !text.starts_with("go");
                        self.queue.push_back(text);
                        if next_turn && self.flooding() {
                            // It still floods, so it is stopped and started again.
                            return Err(Stop::NewGame);
                        }
                        if self.idle {
                            return Ok(Got::Quiet);
                        }
                    }
                },
                Ok(Event::MarkerEnd) | Err(RecvTimeoutError::Disconnected) => {
                    return Err(Stop::Quit);
                }
                Ok(Event::Bytes(generation, data)) if generation == self.generation => {
                    self.bytes = self.bytes.saturating_add(data.len());
                    self.last_output = Instant::now();
                    self.pending.extend(data);
                }
                Ok(Event::End(generation)) if generation == self.generation => {
                    if let Some(engine) = self.engine.as_mut() {
                        // Out of time, it counts as running and silent.
                        if engine.out_of_time {
                            continue;
                        }
                        engine.ended = true;
                    }
                    if !self.pending.is_empty() {
                        if let Some(text) = self.flush_partial()? {
                            self.queue_exit();
                            return Ok(Got::Line(text));
                        }
                    }
                    return Ok(Got::Exit);
                }
                Ok(Event::Bytes(..) | Event::End(_)) => {}
                Err(RecvTimeoutError::Timeout) => {
                    if idle.is_some() && left.is_none_or(|l| l > IDLE) {
                        if let Some(text) = self.flush_partial()? {
                            return Ok(Got::Line(text));
                        }
                    }
                }
            }
        }
    }

    fn flush_partial(&mut self) -> Result<Option<String>, Stop> {
        let data = std::mem::take(&mut self.pending);
        self.skip_newline = true;
        self.publish(&data)
    }

    /// Delivers the end of the engine again on the next call.
    fn queue_exit(&self) {
        let _ = self.sender.try_send(Event::End(self.generation));
    }

    /// Forwards engine output until the marker sends a command.
    pub fn command(&mut self) -> Result<String, Stop> {
        loop {
            if let Some(text) = self.queue.pop_front() {
                return Ok(text);
            }
            self.idle = true;
            let got = self.next(None, &|_| false);
            self.idle = false;
            match got {
                Ok(_) => {}
                Err(stop) => return Err(stop),
            }
        }
    }
}
