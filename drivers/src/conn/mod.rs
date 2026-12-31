//! What the three kinds of connection share.

pub mod text;
pub mod uci;
pub mod xboard;

use std::process::Command;
use std::time::{Duration, Instant};

use crate::link::{self, Got, Link, Stop};
use crate::runcopy::RunCopy;

/// Copies the run folder and builds the command that starts the engine in it.
pub type Launch = Box<dyn Fn() -> Result<(Command, RunCopy), String>>;

/// The `go` line of the marker.
pub struct Go {
    pub line: String,
    pub movetime: Option<u64>,
    wtime: Option<u64>,
    btime: Option<u64>,
    winc: u64,
    binc: u64,
    /// The whole time for an answer that owes a move after a ruling.
    limit: Duration,
}

impl Go {
    pub fn parse(line: &str, limit: Duration) -> Go {
        let words: Vec<&str> = line.split_whitespace().collect();
        let value = |key: &str| {
            words
                .windows(2)
                .find(|w| w[0] == key)
                .and_then(|w| w[1].parse::<u64>().ok())
        };
        Go {
            line: line.to_string(),
            movetime: value("movetime"),
            wtime: value("wtime"),
            btime: value("btime"),
            winc: value("winc").unwrap_or(0),
            binc: value("binc").unwrap_or(0),
            limit,
        }
    }

    /// Remaining time and increment for the side to move, then the other.
    pub fn clock(&self, white: bool) -> Option<(u64, u64, u64)> {
        let (own, other, inc) = if white {
            (self.wtime, self.btime, self.winc)
        } else {
            (self.btime, self.wtime, self.binc)
        };
        own.map(|own| (own, other.unwrap_or(own), inc))
    }

    /// How long after `go` a move may still follow a ruling: the answer limit,
    /// or the time of the move and 5 seconds more if that is longer.
    pub fn patience(&self, white: bool) -> Duration {
        let time = self
            .movetime
            .or(self.clock(white).map(|c| c.0))
            .unwrap_or(1000);
        self.limit
            .max(Duration::from_millis(time.min(600_000)) + GRACE)
    }
}

const GRACE: Duration = Duration::from_secs(5);
/// What a ruling that comes after that time still leaves for a move.
const LAST: Duration = Duration::from_millis(500);
/// How long a board may stay half printed.
const STALL: Duration = Duration::from_secs(5);

/// How one turn of the engine ended.
pub enum Out {
    /// The text that stood where the move belongs.
    Move(String),
    /// The answer ended without a move.
    Ended,
    /// A ruling came, and no move followed in time.
    Expired,
    /// `stop` came.
    Halted,
}

pub trait Connection {
    fn start(&mut self, link: &mut Link) -> Result<(), Stop>;
    fn ready(&mut self, link: &mut Link) -> Result<(), Stop>;
    fn new_game(&mut self, link: &mut Link) -> Result<(), Stop>;
    fn position(&mut self, link: &mut Link, line: &str, moves: Vec<String>) -> Result<(), Stop>;
    /// The position before a move, for an engine that needs it.
    fn position_fen(&mut self, _link: &mut Link, _fen: &str) -> Result<(), Stop> {
        Err(Stop::Limit(
            "this connection cannot pass on a position".into(),
        ))
    }
    /// What the engine answered. A move is returned as the engine wrote it.
    fn go(&mut self, link: &mut Link, go: &Go) -> Result<Out, Stop>;
    /// Stops an engine that may still be thinking, so that it can take the next
    /// position. `false` if only a fresh start will do.
    fn give_up(&mut self, _link: &mut Link) -> Result<bool, Stop> {
        Ok(false)
    }
    /// What to send before stopping the engine.
    fn goodbye(&self) -> Option<String>;
}

/// Whether White is to move in this position, by its second field.
pub fn white_to_move(fen: &str) -> bool {
    fen.split_whitespace().nth(1) != Some("b")
}

/// Waits for engine lines until `read` finds the answer to a turn.
///
/// Silence is left as silence. Only after a ruling does quiet, or the end of
/// the engine, count as an answer without a move. `half` says, given whether a
/// ruling came, that a board is half printed. When nothing more arrives,
/// `stalled` reads it as it is, or goes on waiting.
pub fn answer(
    link: &mut Link,
    patience: Duration,
    partial: &dyn Fn(&str) -> bool,
    half: &dyn Fn(bool) -> bool,
    stalled: &mut dyn FnMut(&mut Link) -> Result<Option<Out>, Stop>,
    mut read: impl FnMut(&mut Link, &str) -> Result<Option<Out>, Stop>,
) -> Result<Out, Stop> {
    let until = Instant::now() + patience;
    let mut deadline = None;
    loop {
        if link.ruled && deadline.is_none() {
            deadline = Some(until.max(Instant::now() + LAST));
        }
        if link.going && link.halted {
            return Ok(Out::Halted);
        }
        let stall = (!link.flooded && half(link.ruled)).then(|| Instant::now() + STALL);
        let first = [deadline, stall].into_iter().flatten().min();
        match link.next(first, partial)? {
            Got::Line(text) => {
                if let Some(found) = read(link, &text)? {
                    return Ok(found);
                }
            }
            Got::Quiet if link.going && link.halted => return Ok(Out::Halted),
            Got::Quiet if stall.is_some() && stall == first => {
                if let Some(found) = stalled(link)? {
                    return Ok(found);
                }
            }
            Got::Quiet => return Ok(Out::Expired),
            Got::Exit if link.ruled => return Ok(Out::Expired),
            Got::Exit => return Err(Stop::Fault("the engine stopped".into())),
        }
    }
}

/// Waits for one particular line during setup.
pub fn wait_for(link: &mut Link, mut found: impl FnMut(&str) -> bool) -> Result<(), Stop> {
    loop {
        match link.next(None, &|_| false)? {
            Got::Line(text) if found(&text) => return Ok(()),
            Got::Exit => return Err(Stop::Fault("the engine stopped".into())),
            _ => {}
        }
    }
}

/// How long an engine that gives no sign has to be quiet before we take it that
/// it has taken in its moves.
const TAKEN: Duration = Duration::from_secs(2);

/// Passes on lines until the engine has been quiet for a while.
pub fn quiet(link: &mut Link, partial: &dyn Fn(&str) -> bool) -> Result<(), Stop> {
    loop {
        match link.next(Some(Instant::now() + TAKEN), partial)? {
            Got::Line(_) => {}
            Got::Quiet => return Ok(()),
            Got::Exit => return Err(Stop::Fault("the engine stopped".into())),
        }
    }
}

/// Passes on lines that arrive within a short time, such as a result that
/// follows a move.
pub fn settle(
    link: &mut Link,
    millis: u64,
    mut read: impl FnMut(&str) -> Result<(), Stop>,
) -> Result<(), Stop> {
    let end = Instant::now() + Duration::from_millis(millis);
    while let Got::Line(text) = link.next(Some(end), &|_| false)? {
        read(&text)?;
    }
    Ok(())
}

/// Translates the answer and writes the lines that end the turn. A score is a
/// ruling only when the answer ended and held no move.
pub fn report(link: &mut Link, result: Result<Out, Stop>) -> Result<(), Stop> {
    // An answer that holds an empty move, and one that just ended, are not
    // the same.
    let (mv, ended, empty) = match result? {
        Out::Move(text) => {
            let said = link.notation.read(&text);
            if let Some(kind) = &said.ruling {
                link::ruling(kind);
            }
            (said.mv, true, true)
        }
        Out::Ended => (None, true, false),
        Out::Expired | Out::Halted => (None, false, false),
    };
    link.flooded = false;
    let score = link.score.take();
    let scored = mv.is_none() && ended && score.is_some();
    if let (true, Some(kind)) = (scored, &score) {
        link::ruling(kind);
    }
    if let (None, true, None, Some(line)) = (&mv, empty, &score, &link.unnamed) {
        link::line(&format!("info string raw unnamed score: {line}"));
    }
    match &mv {
        Some(mv) => link::line(&format!("bestmove {mv}")),
        None if empty || scored || link.ruled => link::line("bestmove (none)"),
        None => link::line("bestmove"),
    }
    Ok(())
}

/// Whether the engine's board has only moves of this game. Its own moves are
/// `None`: the marker may write them in another way than the engine did.
pub fn follows(have: &[Option<String>], moves: &[String]) -> bool {
    have.len() <= moves.len()
        && have
            .iter()
            .zip(moves)
            .all(|(have, mv)| have.as_ref().is_none_or(|h| h == mv))
}

/// The moves that the engine has, with its own left open.
pub fn filled(moves: &[Option<String>]) -> Vec<String> {
    moves
        .iter()
        .map(|m| m.clone().unwrap_or_default())
        .collect()
}
