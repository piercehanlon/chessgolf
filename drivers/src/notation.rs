//! What an engine writes where its move belongs.

use crate::config::Config;
use crate::pattern;

pub struct Notation {
    /// The author's own signs, as (kind, text).
    signs: Vec<(String, String)>,
    /// `#` and `++` announce checkmate.
    mate_marks: bool,
}

/// One answer, translated.
#[derive(Debug, PartialEq)]
pub struct Said {
    /// A ruling that the answer itself carries.
    pub ruling: Option<String>,
    /// The text of the move, for the marker to read. `None` for no move.
    pub mv: Option<String>,
}

impl Notation {
    pub fn from(config: &Config) -> Notation {
        Notation {
            signs: config.patterns("sign."),
            mate_marks: config.get("mark.mate") != Some("no"),
        }
    }

    fn sign(&self, text: &str) -> Option<&str> {
        let found = self.signs.iter().find(|(_, sign)| sign == text);
        found.map(|(kind, _)| kind.as_str())
    }

    /// Whether `{move}` of a line pattern may stand for this text.
    pub fn stands_for_move(&self, text: &str) -> bool {
        self.sign(text).is_some() || pattern::like_move(text)
    }

    pub fn read(&self, text: &str) -> Said {
        let text = text.trim();
        let (bare, mate) = pattern::unmarked(text);
        if let Some(kind) = self.sign(text).or_else(|| self.sign(bare)) {
            let ruling = (kind != "none").then(|| kind.to_string());
            return Said { ruling, mv: None };
        }
        // A mark without a move before it is just text that nobody can read.
        let lone_mark = bare.is_empty() && mate;
        if pattern::no_move(bare) && !lone_mark {
            return Said {
                ruling: None,
                mv: None,
            };
        }
        let mv = if lone_mark { text } else { bare };
        Said {
            ruling: (mate && !lone_mark && self.mate_marks).then(|| "checkmate".into()),
            mv: Some(pattern::two_squares(mv).unwrap_or_else(|| mv.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(extra: &str, text: &str) -> (Option<String>, Option<String>) {
        let config = Config::parse(&format!("format=1\nconnection=uci\n{extra}")).unwrap();
        let said = Notation::from(&config).read(text);
        (said.ruling, said.mv)
    }

    fn mv(text: &str) -> (Option<String>, Option<String>) {
        (None, Some(text.into()))
    }

    fn mate(text: &str) -> (Option<String>, Option<String>) {
        (Some("checkmate".into()), Some(text.into()))
    }

    #[test]
    fn a_move_is_passed_on_as_written() {
        for text in ["Nf3", "exd5", "O-O", "e8=Q", "e1h1", "a1a1", "zz99", "none"] {
            assert_eq!(said("", text), mv(text), "{text}");
        }
        // Only the form of two squares changes, and any letter is kept.
        for (text, sent) in [
            ("E2-E4", "e2e4"),
            ("e2 e4", "e2e4"),
            ("e7xd8=Q", "e7d8q"),
            ("e7e8k", "e7e8k"),
            ("a1a8q", "a1a8q"),
            ("e2e4=", "e2e4="),
            // A bishop from rank 2, not the squares b2 and c3.
            ("B2c3", "B2c3"),
            ("B2xc3", "B2xc3"),
            ("B2C3", "b2c3"),
            ("B2-B3", "b2b3"),
        ] {
            assert_eq!(said("", text), mv(sent), "{text}");
        }
    }

    #[test]
    fn marks_are_taken_off_and_a_mate_mark_is_a_ruling() {
        for text in ["e2e4(=)", "e2e4 (=)", "e2e4+", "e2e4!?"] {
            assert_eq!(said("", text), mv("e2e4"), "{text}");
        }
        assert_eq!(said("", "Qh7#"), mate("Qh7"));
        assert_eq!(said("", "d8h4++ (=)"), mate("d8h4"));
        assert_eq!(said("mark.mate = no", "Qh7#"), mv("Qh7"));
        assert_eq!(said("", "#"), mv("#"));
        assert_eq!(said("", "(=)"), (None, None));
    }

    #[test]
    fn an_en_passant_mark_is_taken_off_and_no_move_is_shortened() {
        for text in [
            "g5f6ep",
            "g5xf6ep",
            "g5xf6 ep",
            "g5xf6e.p.",
            "g5xf6 e.p.",
            "g5xf6 e.p.+",
        ] {
            assert!(pattern::like_move(text), "{text}");
            assert_eq!(said("", text), mv("g5f6"), "{text}");
        }
        assert_eq!(said("", "gxf6 e.p."), mv("gxf6"));
        // A line pattern takes the whole text, not `g5xf6e` with a new piece.
        let shaped = |t: &str| pattern::like_move(t);
        for pattern in ["Move found: {move}", "*found: {move}*"] {
            for line in ["Move found: g5xf6ep", "Move found: g5xf6 e.p."] {
                let found = pattern::matches(pattern, line, &shaped).unwrap();
                assert_eq!(said("", &found), mv("g5f6"), "{pattern}: {line}");
            }
        }
        // Ordinary moves, and text that only ends in those letters.
        for text in ["e2e4", "e7e8q", "e7-e8=Q", "O-O", "Nf3"] {
            assert_eq!(pattern::unmarked(text).0, text);
        }
        for text in ["step", "ep", "e.p.", "depth 4 ep"] {
            assert!(!pattern::like_move(text), "{text}");
        }
        assert_eq!(said("", "e7e8 e"), mv("e7e8e"));
    }

    #[test]
    fn empty_words_and_signs_are_no_move() {
        for text in ["", "0000", "(none)", "@@@@"] {
            assert_eq!(said("", text), (None, None), "{text}");
        }
        let signs = "sign.resign = a1a1\nsign.none = pass\nsign.draw = =";
        assert_eq!(said(signs, "a1a1"), (Some("resign".into()), None));
        assert_eq!(said(signs, "pass"), (None, None));
        assert_eq!(said(signs, "="), (Some("draw".into()), None));
    }

    #[test]
    fn a_line_pattern_finds_the_shapes_of_moves() {
        for text in ["e2e4", "Nbd2", "R1xa3+", "O-O-O#", "exd8=N", "0000"] {
            assert!(pattern::like_move(text), "{text}");
        }
        for text in ["", "zz99", "depth 4", "e2e4 ponder"] {
            assert!(!pattern::like_move(text), "{text}");
        }
    }
}
