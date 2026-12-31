//! XBoard (WinBoard) engines, protocol 1 and 2.

use std::time::{Duration, Instant};

use super::{answer, filled, follows, quiet, settle, wait_for, Connection, Go, Launch, Out};
use crate::config::Config;
use crate::link::{Got, Link, Stop};
use crate::pattern;

pub struct Xboard {
    launch: Launch,
    /// Moves that the engine has on its board, `None` for its own.
    moves: Vec<Option<String>>,
    target: Vec<String>,
    usermove: bool,
    ping: bool,
    time: bool,
    reuse: bool,
    pings: u32,
    upper_promotion: bool,
    /// Whether the engine takes the name of the new piece.
    names: bool,
    level: bool,
    clock: bool,
    level_sent: bool,
    wait: u64,
    pattern: Option<String>,
    /// A line whose answer shows that all moves before it were taken in.
    sync: Option<String>,
}

impl Xboard {
    pub fn new(launch: Launch, config: &Config) -> Xboard {
        Xboard {
            launch,
            moves: Vec::new(),
            target: Vec::new(),
            usermove: false,
            ping: false,
            time: true,
            reuse: true,
            pings: 0,
            upper_promotion: config.get("xboard.promotion") == Some("upper"),
            names: config.names_promotions(),
            level: config.get("xboard.level") != Some("no"),
            clock: config.get("clock") == Some("yes"),
            level_sent: false,
            wait: config
                .get("xboard.wait")
                .and_then(|w| w.parse().ok())
                .unwrap_or(1000),
            pattern: config.get("xboard.move").map(str::to_string),
            sync: config.get("xboard.sync").map(str::to_string),
        }
    }

    /// Reads `feature` lines. An engine that sends none speaks protocol 1.
    fn features(&mut self, link: &mut Link) -> Result<(), Stop> {
        let mut deadline = Instant::now() + Duration::from_millis(self.wait);
        loop {
            let text = match link.next(Some(deadline), &|_| false)? {
                Got::Line(text) => text,
                Got::Quiet => return Ok(()),
                Got::Exit => return Err(Stop::Fault("the engine stopped".into())),
            };
            let Some(list) = text.trim().strip_prefix("feature ") else {
                continue;
            };
            let mut done = false;
            for (name, value) in features(list) {
                match name.as_str() {
                    "usermove" => self.usermove = value == "1",
                    "ping" => self.ping = value == "1",
                    "time" => self.time = value != "0",
                    "reuse" => self.reuse = value != "0",
                    "done" if value == "0" => {
                        deadline = Instant::now() + Duration::from_secs(60);
                    }
                    "done" => done = true,
                    _ => {}
                }
                if name != "done" {
                    link.send(&format!("accepted {name}"))?;
                }
            }
            if done {
                return Ok(());
            }
        }
    }

    /// The words with which an engine turns down a move that was sent.
    fn watch(&self, link: &mut Link, moves: &[String]) {
        link.forget_entered();
        link.illegal = true;
        link.refusals = moves
            .iter()
            .map(|m| format!("Error*{}", self.written(m)))
            .collect();
    }

    fn enter(&self, link: &mut Link, mv: &str) -> Result<(), Stop> {
        let prefix = if self.usermove { "usermove " } else { "" };
        let written = self.written(mv);
        link.enter(&format!("{prefix}{written}"), mv, &written)
    }

    /// Waits until the engine has taken in the moves that were sent.
    fn taken(&mut self, link: &mut Link) -> Result<(), Stop> {
        if self.ping {
            self.ready(link)?;
            link.taken();
            return Ok(());
        }
        let Some(sync) = &self.sync else {
            return quiet(link, &|_| false);
        };
        link.send(sync)?;
        wait_for(link, |l| l.contains(sync.as_str()))?;
        link.check_refused()?;
        link.taken();
        Ok(())
    }

    fn reset(&mut self, link: &mut Link) -> Result<(), Stop> {
        self.moves.clear();
        self.level_sent = false;
        link.send("new")?;
        link.send("force")
    }

    fn written(&self, mv: &str) -> String {
        let mut text = mv.to_string();
        if !self.names {
            text.truncate(4);
        } else if self.upper_promotion && mv.len() == 5 {
            text.truncate(4);
            text.push_str(&mv[4..].to_ascii_uppercase());
        }
        text
    }
}

/// Splits `a=1 b="two words"` into pairs.
fn features(list: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut rest = list.trim();
    while let Some((name, tail)) = rest.split_once('=') {
        let (value, next) = match tail.strip_prefix('"') {
            Some(quoted) => quoted.split_once('"').unwrap_or((quoted, "")),
            None => tail.split_once(' ').unwrap_or((tail, "")),
        };
        found.push((name.trim().to_string(), value.to_string()));
        rest = next.trim_start();
    }
    found
}

/// What stands where the engine's move belongs in a line.
fn move_text(line: &str) -> Option<String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let rest = match words.as_slice() {
        ["move", rest @ ..] => rest,
        [number, "...", rest @ ..] => {
            number.trim_end_matches('.').parse::<u32>().ok()?;
            rest
        }
        [a, b, c, rest @ ..] if format!("{a} {b} {c}").eq_ignore_ascii_case("my move is:") => rest,
        _ => return None,
    };
    (!rest.is_empty()).then(|| rest.join(" "))
}

impl Connection for Xboard {
    fn start(&mut self, link: &mut Link) -> Result<(), Stop> {
        link.start((self.launch)())?;
        (self.usermove, self.ping, self.time, self.reuse) = (false, false, true, true);
        link.send("xboard")?;
        link.send("protover 2")?;
        self.features(link)?;
        self.reset(link)
    }

    fn ready(&mut self, link: &mut Link) -> Result<(), Stop> {
        if !self.ping {
            settle(link, 50, |_| Ok(()))?;
            return link.check_refused();
        }
        self.pings += 1;
        link.send(&format!("ping {}", self.pings))?;
        let pong = format!("pong {}", self.pings);
        wait_for(link, |l| l.trim() == pong)?;
        link.check_refused()
    }

    fn new_game(&mut self, link: &mut Link) -> Result<(), Stop> {
        if !link.running() || !self.reuse {
            return self.start(link);
        }
        self.reset(link)
    }

    fn position(&mut self, link: &mut Link, _: &str, moves: Vec<String>) -> Result<(), Stop> {
        if !follows(&self.moves, &moves) {
            self.new_game(link)?;
        }
        self.target = moves;
        let new = self.target[self.moves.len().min(self.target.len())..].to_vec();
        let Some((last, earlier)) = new.split_last() else {
            return Ok(());
        };
        self.watch(link, &new);
        link.send("force")?;
        if !earlier.is_empty() {
            // What the engine says about these moves is about earlier positions.
            link.start_replay();
            for mv in earlier {
                self.enter(link, mv)?;
            }
            self.taken(link)?;
            link.end_replay();
        }
        self.enter(link, last)?;
        // A refusal that names no move counts only before more is sent.
        settle(link, 100, |_| Ok(()))?;
        link.check_refused()
    }

    fn go(&mut self, link: &mut Link, go: &Go) -> Result<Out, Stop> {
        self.moves = self.target.iter().cloned().map(Some).collect();
        let white = self.moves.len().is_multiple_of(2);
        let mut patience = go.patience(white);
        if self.clock {
            if let Some(millis) = go.movetime {
                // Whole seconds are all that `st` takes, so the engine may use
                // more than it was given.
                let seconds = millis.div_ceil(1000).max(1);
                patience = patience.max(Duration::from_secs(seconds.min(600) + 5));
                link.send(&format!("st {seconds}"))?;
            } else if let Some((own, other, inc)) = go.clock(white) {
                if self.level && !self.level_sent {
                    let (seconds, inc) = (own / 1000, inc / 1000);
                    link.send(&format!(
                        "level 0 {}:{:02} {inc}",
                        seconds / 60,
                        seconds % 60
                    ))?;
                    self.level_sent = true;
                }
                if self.time {
                    link.send(&format!("time {}", own / 10))?;
                    link.send(&format!("otim {}", other / 10))?;
                }
            }
        }
        link.send("go")?;
        let pattern = self.pattern.clone();
        let mut stalled = |_: &mut Link| Ok(None);
        let found = answer(
            link,
            patience,
            &|_| false,
            &|_| false,
            &mut stalled,
            |link, text| {
                let text = text.trim();
                let found = match &pattern {
                    Some(p) => {
                        let shaped = |t: &str| link.notation.stands_for_move(t);
                        pattern::matches(p, text, &shaped).or_else(|| pattern::unread(p, text))
                    }
                    None => move_text(text),
                };
                Ok(found.map(Out::Move))
            },
        )?;
        if let Out::Move(text) = &found {
            if link.notation.read(text).mv.is_some() {
                self.moves.push(None);
                self.target = filled(&self.moves);
                settle(link, 100, |_| Ok(()))?;
            }
        }
        Ok(found)
    }

    fn goodbye(&self) -> Option<String> {
        Some("quit".into())
    }
}
