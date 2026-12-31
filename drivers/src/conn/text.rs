//! Engines that are typed at and print text.
//!
//! With `text.go`, the engine moves when that line is typed. Without it, the
//! engine answers each typed move by itself.

use std::time::{Duration, Instant};

use super::{answer, filled, follows, quiet, settle, white_to_move, Connection, Go, Launch, Out};
use crate::board::{Board, Letters, Reader};
use crate::config::Config;
use crate::link::{self, Got, Link, Stop};
use crate::pattern;

fn incomplete() -> Stop {
    Stop::Limit("the printed board is incomplete".into())
}

pub struct Text {
    launch: Launch,
    reader: Option<Reader>,
    letters: Letters,
    board: Option<Board>,
    /// Moves that the engine has on its board, `None` for its own.
    moves: Vec<Option<String>>,
    target: Vec<String>,
    start_lines: Vec<String>,
    go: Option<String>,
    template: String,
    promotions: Vec<(char, String)>,
    /// Whether the engine takes the name of the new piece.
    names: bool,
    /// For an engine that moves one piece at a time: how to type an entry that
    /// another entry of the same turn follows.
    part: Option<String>,
    white: Option<String>,
    move_pattern: Option<String>,
    prompt: Option<String>,
    reject: Vec<String>,
    quit: Option<String>,
    /// The line that gives the engine a position, with `{fen}`.
    place: Option<String>,
    /// The position of the next turn.
    fen: Option<String>,
    /// Whether the running engine has been given a position.
    placed: bool,
    /// How long to wait for the first board.
    start_wait: Duration,
}

impl Text {
    pub fn new(launch: Launch, config: &Config) -> Result<Text, String> {
        let get = |key: &str| config.get(key).map(str::to_string);
        let text = Text {
            launch,
            reader: Reader::from(config)?,
            letters: Letters::from(config),
            board: None,
            moves: Vec::new(),
            target: Vec::new(),
            start_lines: config.all("text.new").map(str::to_string).collect(),
            go: get("text.go"),
            template: get("text.type").unwrap_or("{from}{to}{promo}".into()),
            promotions: "qrbn"
                .chars()
                .map(|p| {
                    let typed = get(&format!("text.promo.{p}"));
                    (p, typed.unwrap_or(p.to_string()))
                })
                .collect(),
            names: config.names_promotions(),
            part: get("text.one-piece"),
            white: get("text.white"),
            move_pattern: get("text.move"),
            prompt: get("text.prompt"),
            reject: config.all("text.reject").map(str::to_string).collect(),
            quit: get("text.quit"),
            place: get("text.position"),
            fen: None,
            placed: false,
            start_wait: Duration::from_secs(config.start_wait()?),
        };
        if text.part.is_some() && text.go.is_none() {
            return Err("'text.one-piece' needs 'text.go'".into());
        }
        if text.reader.is_none() && text.move_pattern.is_none() {
            return Err("a text engine needs text.board or text.move".into());
        }
        Ok(text)
    }

    /// The line that a person would type for this move.
    fn typed(&self, mv: &str) -> String {
        self.filled_in(&self.template, mv)
    }

    fn filled_in(&self, template: &str, mv: &str) -> String {
        let promo = mv
            .chars()
            .nth(4)
            .filter(|_| self.names)
            .and_then(|p| self.promotions.iter().find(|(c, _)| *c == p))
            .map_or("", |(_, t)| t.as_str());
        template
            .replace("{from}", &mv[0..2])
            .replace("{to}", &mv[2..4])
            .replace("{promo}", promo)
    }

    /// Types a line. What was left of an unfinished board is out of date.
    fn type_line(&mut self, link: &mut Link, line: &str) -> Result<(), Stop> {
        if let Some(reader) = &mut self.reader {
            reader.reset();
        }
        link.send(line)
    }

    fn is_prompt(prompt: &Option<String>, line: &str) -> bool {
        prompt
            .as_deref()
            .is_some_and(|p| pattern::is(p, pattern::strip_ansi(line).trim()))
    }

    /// Waits for the next printed board, or for the answer to end without one.
    fn read_board(
        &mut self,
        link: &mut Link,
        patience: Duration,
    ) -> Result<Result<Board, Out>, Stop> {
        let shown = self.board;
        let Text { reader, prompt, .. } = self;
        let Some(reader) = reader.as_mut() else {
            return Ok(Err(Out::Ended));
        };
        // The board reader is shared by the line tests and the partial test.
        let reader = std::cell::RefCell::new(reader);
        let found = std::cell::Cell::new(None);
        let out = answer(
            link,
            patience,
            &|p| reader.borrow().completes(p) || Self::is_prompt(prompt, p),
            // After a ruling, only a screen can be read as it is.
            &|ruled| reader.borrow().half() && (!ruled || reader.borrow().has_screen()),
            &mut |link| {
                let Some(screen) = reader.borrow_mut().take_screen() else {
                    return Err(incomplete());
                };
                // After a ruling, a screen without a change is not yet an answer.
                if link.ruled && Some(screen) == shown {
                    return Ok(None);
                }
                found.set(Some(screen));
                Ok(Some(Out::Ended))
            },
            |link, line| {
                let board = reader.borrow_mut().line(line);
                if board.is_some() {
                    found.set(board);
                    return Ok(Some(Out::Ended));
                }
                let (half, screen) = (reader.borrow().half(), reader.borrow().has_screen());
                if half && screen && Self::is_prompt(prompt, line) {
                    found.set(reader.borrow_mut().take_screen());
                    return Ok(Some(Out::Ended));
                }
                Self::ended(link, prompt, line, half)
            },
        )?;
        Ok(found.get().ok_or(out))
    }

    /// A prompt after a ruling or a score ends an answer that gave no move.
    fn ended(
        link: &Link,
        prompt: &Option<String>,
        line: &str,
        half: bool,
    ) -> Result<Option<Out>, Stop> {
        if !Self::is_prompt(prompt, line) {
            return Ok(None);
        }
        if link.ruled || link.score.is_some() {
            return Ok(Some(Out::Ended));
        }
        if half {
            return Err(incomplete());
        }
        Ok(None)
    }

    fn wait_prompt(&mut self, link: &mut Link) -> Result<(), Stop> {
        if self.prompt.is_none() {
            return Ok(());
        }
        loop {
            let prompt = &self.prompt;
            match link.next(None, &|p| Self::is_prompt(prompt, p))? {
                Got::Line(line) if Self::is_prompt(&self.prompt, &line) => return Ok(()),
                Got::Line(_) => {}
                Got::Exit => return Err(Stop::Fault("the engine stopped".into())),
                Got::Quiet => {}
            }
        }
    }

    /// Types a move for the side that the engine is not playing.
    fn enter(&mut self, link: &mut Link, mv: &str) -> Result<(), Stop> {
        let mut last = mv.to_string();
        if let Some(part) = self.part.clone() {
            // The engine's own moves have no entry, so what it left undone of
            // its last one is typed first.
            let at = self.moves.len();
            let own = at > 0 && self.moves[at - 1].is_none();
            let mut entries = one_piece(&self.target[..=at], own);
            last = entries.pop().unwrap_or(last);
            for entry in entries {
                let typed = self.filled_in(&part, &entry);
                link.enter(&typed, mv, &typed)?;
                self.wait_prompt(link)?;
            }
        }
        self.enter_line(link, &last)?;
        if self.reader.is_some() {
            let before = self.board;
            // The engine's answer is compared with what it shows now, whatever
            // that is. A ruling may come without a board, such as after the
            // last move: then there is nothing to compare with.
            self.board = self.read_board(link, Duration::from_millis(500))?.ok();
            if self.board.is_none() {
                return Ok(());
            }
            if before == self.board {
                return Err(link::refused(Some(mv)));
            }
        }
        self.wait_prompt(link)?;
        if self.prompt.is_some() {
            link.taken();
        }
        Ok(())
    }

    /// Types a move and notes it as entered.
    fn enter_line(&mut self, link: &mut Link, mv: &str) -> Result<(), Stop> {
        if let Some(reader) = &mut self.reader {
            reader.reset();
        }
        let typed = self.typed(mv);
        link.enter(&typed, mv, &typed)
    }

    /// Enters the moves that the engine does not have yet, for both sides.
    fn catch_up(&mut self, link: &mut Link) -> Result<(), Stop> {
        // With more than one, what the engine says about all but the last is
        // about earlier positions.
        let many = self.target.len() > self.moves.len() + 1;
        while self.moves.len() < self.target.len() {
            let last = self.moves.len() + 1 == self.target.len();
            if many && !last {
                link.start_replay();
            } else if many {
                // Every entered move has had its prompt, the sign that it was
                // taken in. Without one, only quiet is left.
                let missed = self.reader.is_some() && self.board.is_none();
                if self.prompt.is_none() || missed {
                    let prompt = &self.prompt;
                    quiet(link, &|p| Self::is_prompt(prompt, p))?;
                }
                link.end_replay();
            }
            let mv = self.target[self.moves.len()].clone();
            self.enter(link, &mv)?;
            self.moves.push(Some(mv));
        }
        Ok(())
    }

    fn white_next(&self) -> bool {
        match &self.fen {
            Some(fen) => white_to_move(fen),
            None => self.target.len().is_multiple_of(2),
        }
    }

    /// Gives the engine its position and asks for a move.
    fn place(&mut self, link: &mut Link, fen: &str) -> Result<(), Stop> {
        let line = self.place.clone().unwrap_or_default();
        self.board = None;
        self.placed = true;
        self.type_line(link, &line.replace("{fen}", fen))?;
        let Some(go) = self.go.clone() else {
            return Ok(());
        };
        // The board that the engine shows now is what its move is compared with.
        if self.reader.is_some() {
            self.board = self.read_board(link, Duration::from_millis(500))?.ok();
        }
        if self.reader.is_none() || self.board.is_some() {
            self.wait_prompt(link)?;
        }
        self.type_line(link, &go)
    }

    /// Reads the move of an engine that was just asked for it.
    fn reply(
        &mut self,
        link: &mut Link,
        patience: Duration,
        typed: Option<&str>,
    ) -> Result<Out, Stop> {
        if let Some(wanted) = self.move_pattern.clone() {
            let prompt = &self.prompt;
            return answer(
                link,
                patience,
                &|p| Self::is_prompt(prompt, p),
                &|_| false,
                &mut |_| Ok(None),
                |link, line| {
                    let clean = pattern::strip_ansi(line);
                    let clean = clean.trim();
                    let shaped = |t: &str| link.notation.stands_for_move(t);
                    let found = pattern::matches(&wanted, clean, &shaped)
                        .or_else(|| pattern::unread(&wanted, clean));
                    match found {
                        Some(text) => Ok(Some(Out::Move(text))),
                        None => Self::ended(link, prompt, line, false),
                    }
                },
            );
        }
        let Some(start) = self.board else {
            return match self.read_board(link, patience)? {
                Err(out) => Ok(out),
                Ok(_) if link.ruled => Ok(Out::Ended),
                Ok(_) => Err(Stop::Limit("there is no board to compare with".into())),
            };
        };
        let white = self.white_next();
        // The board that the reply starts from. An engine may first print the
        // board with only the typed move, or both moves at once.
        let mut base = match typed {
            Some(mv) => self.letters.applied(&start, mv, !white),
            None => start,
        };
        let mut waiting_for_echo = typed.is_some();
        // Cleared when a board shows the typed move and nothing else. Until
        // then, a board may show that move and the reply together.
        let mut together = typed.is_some();
        loop {
            let after = match self.read_board(link, patience)? {
                Ok(board) => board,
                Err(out) => return Ok(out),
            };
            if waiting_for_echo {
                if after == start {
                    return Err(link::refused(typed));
                }
                waiting_for_echo = false;
                // The engine's own picture of the typed move, right or wrong.
                let seen = self.letters.read_move(&start, &after);
                if after == base
                    || seen.ok().flatten().as_deref() == typed
                    || typed.is_some_and(|mv| Letters::only(&start, &after, mv))
                {
                    base = after;
                    together = false;
                    self.board = Some(after);
                    continue;
                }
            }
            let read = if together {
                self.letters.answer_to(&start, &base, &after)
            } else {
                self.letters.read_move(&base, &after)
            };
            match read.map_err(Stop::Change)? {
                Some(mv) => {
                    self.board = Some(after);
                    return Ok(Out::Move(mv));
                }
                // With a typed move, the same board again is not yet a reply.
                None if typed.is_some() => {}
                None => return Ok(Out::Ended),
            }
        }
    }
}

/// The entries for the last of `moves`, for an engine that moves one piece at a
/// time: the king and then the rook for castling, and for a capture en passant
/// first the pawn onto the captured one and then to its square. With `own`, the
/// move before was the engine's: if that castled, the rook's entry comes first.
///
/// The moves are those of a whole game from the normal start. Only the pieces
/// on the squares are followed, and nothing is checked.
fn one_piece(moves: &[String], own: bool) -> Vec<String> {
    let mut board = *b"RNBQKBNRPPPPPPPP................................pppppppprnbqkbnr";
    let at = |name: &str| {
        let b = name.as_bytes();
        usize::from(b[1] - b'1') * 8 + usize::from(b[0] - b'a')
    };
    // The entries of each move, played on the board one after the other.
    let mut play = |mv: &str| {
        let (from, to) = (&mv[0..2], &mv[2..4]);
        let (start, end) = (at(from), at(to));
        let piece = board[start].to_ascii_lowercase();
        let mut entries = vec![mv.to_string()];
        if piece == b'k' && (start % 8).abs_diff(end % 8) == 2 {
            let rank = &from[1..];
            let (corner, passed) = if end > start { ('h', 'f') } else { ('a', 'd') };
            entries.push(format!("{corner}{rank}{passed}{rank}"));
        } else if piece == b'p' && start % 8 != end % 8 && board[end] == b'.' {
            let beside = format!("{}{}", &to[0..1], &from[1..]);
            entries = vec![format!("{from}{beside}"), format!("{beside}{to}")];
        }
        for entry in &entries {
            let (start, end) = (at(&entry[0..2]), at(&entry[2..4]));
            board[end] = board[start];
            board[start] = b'.';
        }
        if let Some(&new) = mv.as_bytes().get(4) {
            board[end] = if board[end].is_ascii_uppercase() {
                new.to_ascii_uppercase()
            } else {
                new
            };
        }
        (entries, piece)
    };
    let mut before = Vec::new();
    let mut entries = Vec::new();
    for (i, mv) in moves.iter().enumerate() {
        let (found, piece) = play(mv);
        if i + 1 == moves.len() {
            entries = found;
        } else if i + 2 == moves.len() && own && piece == b'k' {
            before = found[1..].to_vec();
        }
    }
    before.append(&mut entries);
    before
}

impl Connection for Text {
    fn start(&mut self, link: &mut Link) -> Result<(), Stop> {
        link.start((self.launch)())?;
        link.refusals = self.reject.clone();
        self.moves.clear();
        self.target.clear();
        self.board = None;
        self.placed = false;
        link.forget_entered();
        if let Some(reader) = &mut self.reader {
            reader.clear();
        }
        for line in &self.start_lines {
            link.send(line)?;
        }
        if self.reader.is_some() {
            self.board = self.read_board(link, self.start_wait)?.ok();
        }
        self.wait_prompt(link)
    }

    fn ready(&mut self, link: &mut Link) -> Result<(), Stop> {
        if !link.running() {
            return Err(Stop::Fault("the engine stopped".into()));
        }
        settle(link, 20, |_| Ok(()))?;
        link.check_refused()
    }

    fn new_game(&mut self, link: &mut Link) -> Result<(), Stop> {
        // A fresh start is the only reset that every text engine has.
        if link.running() && self.moves.is_empty() && !self.placed {
            return Ok(());
        }
        self.start(link)
    }

    fn position(&mut self, link: &mut Link, _: &str, moves: Vec<String>) -> Result<(), Stop> {
        if !follows(&self.moves, &moves) {
            self.start(link)?;
        }
        self.target = moves;
        link.forget_entered();
        if self.go.is_some() {
            self.catch_up(link)?;
        }
        Ok(())
    }

    fn position_fen(&mut self, link: &mut Link, fen: &str) -> Result<(), Stop> {
        link.forget_entered();
        self.fen = Some(fen.to_string());
        Ok(())
    }

    fn go(&mut self, link: &mut Link, go: &Go) -> Result<Out, Stop> {
        let white = self.white_next();
        let patience = go.patience(white);
        let new = self.target[self.moves.len().min(self.target.len())..].to_vec();
        let found = if let Some(fen) = self.fen.clone() {
            self.place(link, &fen)?;
            self.reply(link, patience, None)?
        } else if let Some(line) = self.go.clone() {
            self.type_line(link, &line)?;
            self.reply(link, patience, None)?
        } else {
            let typed = match new.as_slice() {
                [] => {
                    if let (true, Some(line)) = (self.moves.is_empty(), &self.white) {
                        let line = line.clone();
                        self.type_line(link, &line)?;
                    }
                    None
                }
                [mv] => {
                    self.enter_line(link, mv)?;
                    self.moves.push(Some(mv.clone()));
                    Some(mv.clone())
                }
                _ => {
                    return Err(Stop::Limit(
                        "the engine cannot take the moves of both sides".into(),
                    ))
                }
            };
            self.reply(link, patience, typed.as_deref())?
        };
        if let Out::Move(text) = &found {
            if link.notation.read(text).mv.is_some() {
                // With positions, there is no game to keep track of.
                if self.fen.is_none() {
                    self.moves.push(None);
                    self.target = filled(&self.moves);
                }
                // A prompt left unfinished would join the next line.
                let prompt = &self.prompt;
                let end = Instant::now() + Duration::from_millis(100);
                while let Got::Line(_) = link.next(Some(end), &|p| Self::is_prompt(prompt, p))? {}
            }
        }
        Ok(found)
    }

    fn goodbye(&self) -> Option<String> {
        self.quit.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::one_piece;

    fn entries(moves: &str, own: bool) -> Vec<String> {
        let moves: Vec<String> = moves.split(' ').map(String::from).collect();
        one_piece(&moves, own)
    }

    const BOTH_CASTLE: &str = "e2e4 e7e5 g1f3 d7d6 f1c4 c8e6 e1g1 b8c6 d2d3 d8d7 b1c3 e8c8";

    #[test]
    fn castling_is_the_king_and_then_the_rook() {
        let white = "e2e4 e7e5 g1f3 d7d6 f1c4 c8e6 e1g1";
        assert_eq!(entries(white, false), ["e1g1", "h1f1"]);
        assert_eq!(entries(BOTH_CASTLE, false), ["e8c8", "a8d8"]);
        // A king that moves one square, and another piece that moves two files.
        assert_eq!(entries("e2e4 e7e5 e1e2", false), ["e1e2"]);
        assert_eq!(entries("g1f3 e7e5 f3d4", false), ["f3d4"]);
    }

    #[test]
    fn the_engine_s_own_castling_is_finished_before_the_next_entry() {
        let moves = "e2e4 e7e5 g1f3 d7d6 f1c4 c8e6 e1g1 b8c6";
        assert_eq!(entries(moves, true), ["h1f1", "b8c6"]);
        assert_eq!(entries(moves, false), ["b8c6"]);
        assert_eq!(entries("e2e4 e7e5", true), ["e7e5"]);
    }

    #[test]
    fn en_passant_goes_sideways_and_then_forward() {
        assert_eq!(entries("e2e4 a7a6 e4e5 d7d5 e5d6", false), ["e5d5", "d5d6"]);
        assert_eq!(
            entries("a2a3 d7d5 a3a4 d5d4 e2e4 d4e3", false),
            ["d4e4", "e4e3"]
        );
        // A capture of a piece that is there is one entry.
        assert_eq!(entries("e2e4 d7d5 e4d5", false), ["e4d5"]);
    }
}
