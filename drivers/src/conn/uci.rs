//! UCI engines, and the web bridge, which speaks the same messages.

use std::time::{Duration, Instant};

use super::{answer, wait_for, white_to_move, Connection, Go, Launch, Out};
use crate::link::{Got, Link, Stop};
use crate::pattern;

pub struct Uci {
    launch: Launch,
    send: Vec<String>,
    white: bool,
    /// Whether the engine takes the name of the new piece.
    names: bool,
    /// Whether `stop` makes it answer. The web bridge does not read it.
    stoppable: bool,
    /// Sent in place of `go movetime`, with `{movetime}` filled in.
    go_line: Option<String>,
    /// The color, White or not, for which the engine names the squares as seen
    /// from the other side.
    turned: Option<bool>,
}

/// How long an engine has to answer `stop`.
const STOPPING: Duration = Duration::from_secs(2);

impl Uci {
    pub fn new(launch: Launch, send: Vec<String>, names: bool, stoppable: bool) -> Uci {
        Uci {
            launch,
            send,
            white: true,
            names,
            stoppable,
            go_line: None,
            turned: None,
        }
    }

    pub fn go_line(mut self, line: Option<&str>) -> Uci {
        self.go_line = line.map(str::to_string);
        self
    }

    pub fn turned(mut self, color: Option<&str>) -> Uci {
        self.turned = color.map(|color| color == "white");
        self
    }
}

/// A move's two squares as they are on a board turned by half a circle. Text
/// that does not begin with two squares is left as it is. Whether the move is
/// allowed is not looked at.
fn half_turn(mv: &str) -> String {
    let squares = matches!(
        mv.as_bytes(),
        [b'a'..=b'h', b'1'..=b'8', b'a'..=b'h', b'1'..=b'8', ..]
    );
    if !squares {
        return mv.to_string();
    }
    let turn = |(at, byte): (usize, u8)| match byte {
        b'a'..=b'h' if at < 4 => (b'a' + b'h' - byte) as char,
        b'1'..=b'8' if at < 4 => (b'1' + b'8' - byte) as char,
        _ => byte as char,
    };
    let head = mv.bytes().take(4).enumerate().map(turn);
    head.chain(mv[4..].chars()).collect()
}

impl Connection for Uci {
    fn start(&mut self, link: &mut Link) -> Result<(), Stop> {
        link.start((self.launch)())?;
        link.send("uci")?;
        wait_for(link, |l| l.trim() == "uciok")?;
        self.send.iter().try_for_each(|l| link.send(l))
    }

    fn ready(&mut self, link: &mut Link) -> Result<(), Stop> {
        link.send("isready")?;
        wait_for(link, |l| l.trim() == "readyok")
    }

    fn new_game(&mut self, link: &mut Link) -> Result<(), Stop> {
        if !link.running() {
            return self.start(link);
        }
        link.send("ucinewgame")
    }

    fn position(&mut self, link: &mut Link, line: &str, moves: Vec<String>) -> Result<(), Stop> {
        self.white = moves.len().is_multiple_of(2);
        if self.names || moves.is_empty() {
            return link.send(line);
        }
        let short: Vec<&str> = moves.iter().map(|m| &m[..4]).collect();
        link.send(&format!("position startpos moves {}", short.join(" ")))
    }

    fn position_fen(&mut self, link: &mut Link, fen: &str) -> Result<(), Stop> {
        self.white = white_to_move(fen);
        link.send(&format!("position fen {fen}"))
    }

    fn go(&mut self, link: &mut Link, go: &Go) -> Result<Out, Stop> {
        match (&self.go_line, go.movetime) {
            (Some(line), Some(ms)) => link.send(&line.replace("{movetime}", &ms.to_string()))?,
            // The marker's own clock line, or an engine that takes it as it is.
            _ => link.send(&go.line)?,
        }
        let patience = go.patience(self.white);
        let turn = self.turned == Some(self.white);
        answer(
            link,
            patience,
            &|_| false,
            &|_| false,
            &mut |_| Ok(None),
            |_, text| {
                let mut words = text.split_whitespace();
                if words.next() != Some("bestmove") {
                    return Ok(None);
                }
                let mut mv = words.next().unwrap_or("").to_string();
                if turn {
                    mv = half_turn(&mv);
                }
                // Marks may stand apart from the move.
                for mark in words.take_while(|w| pattern::unmarked(w).0.is_empty()) {
                    mv.push_str(mark);
                }
                Ok(Some(Out::Move(mv)))
            },
        )
    }

    fn give_up(&mut self, link: &mut Link) -> Result<bool, Stop> {
        if !self.stoppable {
            return Ok(false);
        }
        link.send("stop")?;
        let until = Instant::now() + STOPPING;
        loop {
            match link.next(Some(until), &|_| false)? {
                // The move that comes now is thrown away.
                Got::Line(text) if text.split_whitespace().next() == Some("bestmove") => {
                    return Ok(true)
                }
                Got::Line(_) => {}
                Got::Quiet | Got::Exit => return Ok(false),
            }
        }
    }

    fn goodbye(&self) -> Option<String> {
        Some("quit".into())
    }
}
