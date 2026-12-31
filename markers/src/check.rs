//! Tier tests and whole games for one engine, and its scorecard.

use crate::driver::{self, Limits};
use crate::games::{self, Games};
use crate::inputs::{Engine, Review};
use crate::play::{self, Conduct, Spec};
use crate::scorecard;
use crate::testfile::{self, Test};
use crate::testrun::{self, Outcome};
use crate::tier::{self, Tests};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Extra games are added in steps of this size, half of them plain. It does not
/// depend on the number of jobs, so that the results do not either.
const STEP: usize = 4;

pub struct Request<'a> {
    pub command: &'a str,
    pub tests: &'a Path,
    /// Plain games, and as many random ones, before any extra game.
    pub games: usize,
    /// The most games in all.
    pub max_games: usize,
    /// Tests or games run at the same time.
    pub jobs: usize,
    pub seed: u64,
    /// Leave out what remains once the engine is disqualified.
    pub stop_early: bool,
    pub out: &'a Path,
    pub review: Review,
    pub engine: Engine,
    pub limits: Limits,
}

/// Where the engine was placed, and the tier that is proven.
#[derive(Debug, PartialEq, Eq)]
pub struct Placing {
    pub placed: &'static str,
    pub tested: &'static str,
}

/// How many games there are to be once the next step is played, or `None` when
/// no more are needed.
fn next_games(played: usize, first: usize, most: usize, needed: bool) -> Option<usize> {
    let next = if played < first {
        first
    } else if needed {
        most.min(played + STEP)
    } else {
        played
    };
    (next > played).then_some(next)
}

/// Whether the engine needs games for kinds that its tests cannot show.
fn lacking(tests: &Tests, setup: bool) -> bool {
    let cannot = |t: &Outcome| t.refused.is_some() || t.stopped_after_report;
    !setup || tests.iter().flatten().any(cannot)
}

/// Whether the step that starts now has games with the pawn-running opponent,
/// and if so, whether its pawns also wait to capture en passant. Only added
/// games do, while the opponent's promotion or en passant capture is missing.
fn runners(games: &Games, tests: &Tests, setup: bool, first: usize) -> Option<bool> {
    if games.wanted < first || !lacking(tests, setup) {
        return None;
    }
    let mut settled = tests.clone();
    tier::settle(&mut settled, games);
    let missing = tier::wanted_kinds(&settled, games);
    let waits = missing.contains("opponent-en-passant");
    (waits || missing.contains("opponent-promotes")).then_some(waits)
}

/// Every second random game of an added step, in both colors, by the game
/// number alone.
fn pawn_game(number: usize, random_only: bool) -> bool {
    // Which random game this is, counting plain ones out.
    let random = if random_only { number } else { number / 2 };
    matches!(random % 4, 1 | 2)
}

/// The next step: where it ends, and whether it has random games only. An engine
/// without `setup` also needs games for the kinds that no test could show, and
/// plain games never show those.
fn next_step(
    games: &Games,
    tests: &Tests,
    setup: bool,
    first: usize,
    most: usize,
) -> Option<(usize, bool)> {
    let unseen = !tier::all_seen(tests, games);
    let mut settled = tests.clone();
    tier::settle(&mut settled, games);
    let kinds = lacking(tests, setup) && tier::wants_games(&settled, games);
    let end = next_games(games.wanted, first, most, unseen || kinds)?;
    Some((end, games.wanted >= first && !unseen))
}

/// Plain and random games take turns, and so do the colors within each kind, unless
/// the engine plays only one. A step of random games only alternates the colors.
/// Returns whether the game is plain and the engine White.
fn pairing(number: usize, only: Option<bool>, random_only: bool) -> (bool, bool) {
    let (plain, white) = if random_only {
        (false, number.is_multiple_of(2))
    } else {
        (number.is_multiple_of(2), (number / 2).is_multiple_of(2))
    };
    (plain, only.unwrap_or(white))
}

/// Whether a random game is one of those in which the marker prefers the moves
/// that Par tests ask about: half of them, by the game number alone.
fn eager(number: usize) -> bool {
    number % 8 < 4
}

/// Calls `work` for each number below `count`, `jobs` at a time. The results are
/// in the order of the numbers.
fn each<T: Send>(count: usize, jobs: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let take = || {
        let mut done = Vec::new();
        loop {
            let number = next.fetch_add(1, Ordering::Relaxed);
            if number >= count {
                return done;
            }
            done.push((number, work(number)));
        }
    };
    let mut done: Vec<(usize, T)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..jobs.clamp(1, count.max(1)))
            .map(|_| scope.spawn(take))
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().expect("a worker does not panic"))
            .collect()
    });
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

const SKIPPED: &str = "not run: the engine is disqualified";

fn skipped(test: &Test) -> Outcome {
    Outcome {
        id: test.id.clone(),
        condition: test.condition.clone(),
        kind: test.kind,
        why: SKIPPED.into(),
        white: Some(test.moves.len().is_multiple_of(2)),
        ..Outcome::default()
    }
}

/// The test files of each tier. New Albatross positions are run with that tier.
const FILES: [(usize, &str); 5] = [
    (0, "par"),
    (1, "birdie"),
    (2, "eagle"),
    (3, "albatross"),
    (3, "albatross-new"),
];

/// Reads and replays every test, before the engine runs.
fn read_tests(dir: &Path) -> Result<Vec<(usize, Test)>, String> {
    if !dir.is_dir() {
        return Err(format!("no tests folder: {}", dir.display()));
    }
    let mut all = Vec::new();
    let mut ids = BTreeSet::new();
    for (level, file) in FILES {
        let path = dir.join(format!("{file}.txt"));
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            // A tier without tests cannot be passed.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
        };
        let tests = testfile::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        for test in tests {
            testfile::replay(&test).map_err(|e| format!("{}: {e}", test.id))?;
            if !ids.insert(test.id.clone()) {
                return Err(format!("duplicate id {}", test.id));
            }
            all.push((level, test));
        }
    }
    Ok(all)
}

/// What the tests and the games of one run share.
struct Run<'a> {
    request: &'a Request<'a>,
    /// The color of an engine that plays only one; true for White.
    only: Option<bool>,
    /// Whether it can be brought into any position.
    setup: bool,
    disqualified: AtomicBool,
}

impl Run<'_> {
    fn halt(&self) -> bool {
        self.request.stop_early && self.disqualified.load(Ordering::Relaxed)
    }

    fn disqualify(&self, yes: bool) {
        self.disqualified.fetch_or(yes, Ordering::Relaxed);
    }

    fn tests(&self, all: &[(usize, Test)]) -> Result<Tests, String> {
        let Request {
            command,
            limits,
            out,
            jobs,
            ..
        } = *self.request;
        let outcomes = each(all.len(), jobs, |i| {
            if self.halt() {
                return Ok(skipped(&all[i].1));
            }
            let outcome = testrun::run(command, &all[i].1, limits, out)?;
            // Some mistakes are taken back once the games are known.
            let open = all[i].1.kind == "opponent-en-passant" && all[i].0 == 0;
            let open = open || outcome.refused.is_some();
            self.disqualify(!outcome.mistakes.is_empty() && !open);
            Ok::<_, String>(outcome)
        });
        let mut tests = Tests::default();
        for ((level, _), outcome) in all.iter().zip(outcomes) {
            tests[*level].push(outcome?);
        }
        Ok(tests)
    }

    /// Plays one game and writes its record. `None` when it was left out.
    fn game(
        &self,
        number: usize,
        random_only: bool,
        runners: Option<bool>,
    ) -> Result<Option<Game>, String> {
        if self.halt() {
            return Ok(None);
        }
        let (plain, engine_white) = pairing(number, self.only, random_only);
        let own = Spec::Command(self.request.command.to_string());
        let seed = self.request.seed.wrapping_add(number as u64);
        let waits = runners.filter(|_| !plain && pawn_game(number, random_only));
        let other = if plain {
            Spec::Plain(seed)
        } else if let Some(waits) = waits {
            Spec::Pawns { seed, waits }
        } else if eager(number) {
            Spec::Eager(seed)
        } else {
            Spec::Random(seed)
        };
        let runs = waits.is_some();
        let (white, black) = if engine_white {
            (own, other)
        } else {
            (other, own)
        };
        let played = play::play(&white, &black, self.request.limits);
        let conduct = if engine_white {
            played.white
        } else {
            played.black
        };
        let mut record = conduct.record.clone();
        let kind = match runs {
            _ if plain => "plain",
            true => "pawn",
            false => "random",
        };
        record.push(format!("{kind} game"));
        record.push(format!("result {} ({})", played.result, played.reason));
        record.push(format!("moves {}", played.moves.join(" ")));
        testrun::write_record(self.request.out, &games::id(number), &record)?;
        self.disqualify(conduct.mistake.is_some());
        Ok(Some(Game {
            conduct,
            white: engine_white,
            plain,
            finished: played.finished,
        }))
    }

    fn games(&self, tests: &Tests) -> Result<Games, String> {
        let mut games = Games {
            no_setup: !self.setup,
            ..Games::default()
        };
        let first = self.request.games.saturating_mul(2);
        let mut left_out = 0;
        let most = self.request.max_games;
        (games.first, games.most) = (first, most);
        while let Some((next, random_only)) =
            next_step(&games, tests, self.setup, first, most).filter(|_| !self.halt())
        {
            let start = games.wanted;
            let runners = runners(&games, tests, self.setup, first);
            let done = each(next - start, self.request.jobs, |i| {
                self.game(start + i, random_only, runners)
            });
            for (number, done) in (start..).zip(done) {
                match done? {
                    None => left_out += 1,
                    Some(game) if game.finished => {
                        games.add(&game.conduct, game.white, game.plain, number);
                    }
                    Some(_) => {}
                }
            }
            games.wanted = next;
        }
        // Games left out on purpose are not a gap.
        games.wanted -= left_out;
        Ok(games)
    }
}

/// One game of the engine.
struct Game {
    conduct: Conduct,
    white: bool,
    plain: bool,
    finished: bool,
}

/// Runs everything and writes `<out>/<name>.json`.
pub fn check(request: Request) -> Result<Placing, String> {
    let all = read_tests(request.tests)?;
    let (engine, out) = (&request.engine, request.out);
    if !engine.warnings.is_empty() {
        testrun::write_record(out, "build", &engine.warnings)?;
    }
    let abilities = driver::open(request.command, request.limits)
        .ok()
        .map(|(_, abilities)| abilities);
    let driver_version = engine
        .driver_version
        .clone()
        .unwrap_or_else(|| abilities.as_ref().map(|a| a.id.clone()).unwrap_or_default());
    let run = Run {
        request: &request,
        setup: abilities.as_ref().is_none_or(|a| a.setup),
        // An engine with one color plays all its games with it.
        only: abilities.filter(|a| a.white != a.black).map(|a| a.white),
        disqualified: AtomicBool::new(false),
    };
    let mut tests = run.tests(&all)?;
    let games = run.games(&tests)?;
    tier::settle(&mut tests, &games);
    let tier = tier::decide(&tests, &games, &request.review);
    let card = scorecard::card(
        engine,
        &driver_version,
        &request.review,
        &tests,
        &games,
        &tier,
        request.limits.changed_answer_limit(),
    );
    let path = out.join(format!("{}.json", engine.name));
    std::fs::create_dir_all(out)
        .and_then(|()| std::fs::write(&path, card.to_text()))
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(Placing {
        placed: tier.placed,
        tested: tier.tested,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake;
    use crate::json::{self, Value};

    fn test(id: &str, kind: &str, expected: &str) -> String {
        format!("test {id}\ncondition Par 1\nkind {kind}\nexpect {expected}\n\n")
    }

    /// A folder of its own with these test files.
    fn folder(name: &str, files: &[(&str, String)]) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("marker-{name}-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("tests")).unwrap();
        for (file, text) in files {
            std::fs::write(dir.join("tests").join(file), text).unwrap();
        }
        dir
    }

    fn run(
        dir: &Path,
        out: &str,
        command: &str,
        jobs: usize,
        stop_early: bool,
    ) -> (Placing, Value) {
        run_games(dir, out, command, jobs, stop_early, (2, 14))
    }

    fn run_games(
        dir: &Path,
        out: &str,
        command: &str,
        jobs: usize,
        stop_early: bool,
        (games, max_games): (usize, usize),
    ) -> (Placing, Value) {
        let out = dir.join(out);
        let placing = check(Request {
            command,
            tests: &dir.join("tests"),
            games,
            max_games,
            jobs,
            seed: 1,
            stop_early,
            out: &out,
            review: Review::default(),
            engine: Engine {
                name: "fake".into(),
                ..Engine::default()
            },
            limits: Limits {
                movetime: 50,
                start: 2000,
                fixed: 700,
            },
        })
        .unwrap();
        let card = std::fs::read_to_string(out.join("fake.json")).unwrap();
        (placing, Value::parse(&card).unwrap())
    }

    fn remove(dir: &Path) {
        // The folder is our own, under the temporary folder.
        let mut folders = vec![dir.to_path_buf()];
        let mut at = 0;
        while at < folders.len() {
            for entry in std::fs::read_dir(&folders[at]).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    std::fs::remove_file(path).unwrap();
                }
            }
            at += 1;
        }
        for folder in folders.iter().rev() {
            std::fs::remove_dir(folder).unwrap();
        }
    }

    fn played(card: &Value, key: &str) -> Value {
        card.get("games").unwrap().get(key).unwrap().clone()
    }

    #[test]
    fn extra_games_come_in_small_steps_while_something_is_needed() {
        assert_eq!(next_games(0, 8, 40, true), Some(8));
        assert_eq!(next_games(0, 8, 40, false), Some(8));
        assert_eq!(next_games(8, 8, 40, false), None);
        assert_eq!(next_games(8, 8, 40, true), Some(12));
        assert_eq!(next_games(34, 8, 36, true), Some(36));
        assert_eq!(next_games(36, 8, 36, true), None);
        let random: Vec<_> = (8..12).map(|n| pairing(n, None, true)).collect();
        assert_eq!(
            random,
            [(false, true), (false, false), (false, true), (false, false)]
        );
        assert!((0..4).all(|n| pairing(n, Some(false), true) == (false, false)));
        let pairs: Vec<_> = (0..4).map(|n| pairing(n, None, false)).collect();
        assert_eq!(
            pairs,
            [(true, true), (false, true), (true, false), (false, false)]
        );
        assert!((0..8).all(|n| !pairing(n, Some(false), false).1));
    }

    #[test]
    fn more_games_follow_until_pieces_castles_and_a_double_step_are_seen() {
        let (tests, mut games) = (crate::tier::tests::passed(), crate::tier::tests::clean());
        games.wanted = 8;
        let step = |tests: &Tests, games: &Games| next_step(games, tests, true, 8, 40);
        games.seen.remove("en-passant");
        assert_eq!(step(&tests, &games), None);
        for special in ["castle-short", "castle-long", "double-step"] {
            let mut games = games.clone();
            games.seen.remove(special);
            assert_eq!(step(&tests, &games), Some((12, false)), "{special}");
            // What a test has shown needs no game.
            let mut tests = tests.clone();
            tests[1][0].made.insert(special);
            assert_eq!(step(&tests, &games), None, "{special}");
        }
        games.pieces.remove(&'K');
        assert_eq!(step(&tests, &games), Some((12, false)));
        let mut tests = tests.clone();
        tests[0][0].pieces.insert('K');
        assert_eq!(step(&tests, &games), None);
    }

    #[test]
    fn an_engine_without_setup_gets_random_games_for_the_kinds_it_lacks() {
        let mut tests = crate::tier::tests::passed();
        tests[1].push(crate::tier::tests::outcome(
            "pin",
            testrun::Verdict::NotTestable,
        ));
        let mut games = crate::tier::tests::clean();
        games.wanted = 8;
        // Its end, and whether only random games are added.
        let step = |games: &Games, setup| next_step(games, &tests, setup, 8, 40);
        assert_eq!(step(&games, false), Some((12, true)));
        assert_eq!(step(&games, true), None);
        // While a piece is unseen, plain games are played as well.
        games.pieces.remove(&'K');
        assert_eq!(step(&games, false), Some((12, false)));
        assert_eq!(step(&games, true), Some((12, false)));
        games.wanted = 40;
        assert_eq!(step(&games, false), None);
        // The first set is half plain whatever is missing.
        games.wanted = 0;
        assert_eq!(step(&games, false), Some((8, false)));
    }

    #[test]
    fn checks_an_engine_from_start_to_finish() {
        let dir = folder("check", &[("par.txt", test("par-1", "first-move", "move"))]);
        let command = fake::scripted(&[(0, "echo bestmove e2e4")]);
        let (placing, card) = run(&dir, "out", &command, 1, false);
        // It gives no second move, which is a stop.
        assert_eq!((placing.placed, placing.tested), ("bogey", "Bogey"));
        assert_eq!(played(&card, "played"), json::num(14));
        assert_eq!(played(&card, "clean"), json::num(0));
        remove(&dir);
    }

    #[test]
    fn new_positions_are_albatross_tests() {
        let dir = folder(
            "new",
            &[
                ("albatross.txt", test("albatross-1", "first-move", "move")),
                (
                    "albatross-new.txt",
                    test("albatross-2", "first-move", "move"),
                ),
            ],
        );
        let command = fake::scripted(&[(0, "echo bestmove e2e4")]);
        let (_, card) = run(&dir, "out", &command, 1, false);
        let Some(Value::Arr(tests)) = card.get("tests") else {
            panic!("no tests");
        };
        assert_eq!(tests.len(), 2);
        assert_eq!(tests[1].get("tier"), Some(&json::str("Albatross")));
        remove(&dir);
    }

    #[test]
    fn results_do_not_depend_on_the_number_of_jobs() {
        let order = each(20, 4, |i| {
            // Later numbers finish first.
            std::thread::sleep(std::time::Duration::from_millis(20 - i as u64));
            i
        });
        assert_eq!(order, (0..20).collect::<Vec<_>>());

        let file: String = (1..=6)
            .map(|n| {
                let expected = if n % 2 == 0 { "move" } else { "move d2d4" };
                test(&format!("par-{n}"), "first-move", expected)
            })
            .collect();
        let dir = folder("jobs", &[("par.txt", file)]);
        let command = fake::scripted(&[(0, "echo bestmove e2e4")]);
        let card = |jobs: usize| {
            let (_, card) = run(&dir, &format!("out-{jobs}"), &command, jobs, false);
            // The king never moves, so games are added up to the most allowed.
            for (key, count) in [("played", 14), ("plain", 7), ("random", 7)] {
                assert_eq!(played(&card, key), json::num(count), "{key}");
            }
            let time = format!(
                "\"slowest_ms\": {}",
                played(&card, "slowest_ms").to_text().trim()
            );
            card.to_text().replace(&time, "")
        };
        let one = card(1);
        for jobs in [2, 4, 16] {
            assert_eq!(card(jobs), one, "{jobs} jobs");
        }
        remove(&dir);
    }

    #[test]
    fn stopping_early_leaves_the_rest_out() {
        let file: String = (1..=3)
            .map(|n| test(&format!("par-{n}"), "first-move", "move"))
            .collect();
        let dir = folder("early", &[("par.txt", file)]);
        let command = fake::scripted(&[(0, "echo bestmove e2e5")]);
        let (placing, card) = run(&dir, "out", &command, 1, true);
        assert_eq!(placing.tested, "Bogey");
        let Some(Value::Arr(tests)) = card.get("tests") else {
            panic!("no tests");
        };
        assert_eq!(tests[2].get("verdict"), Some(&json::str("not run")));
        assert_eq!(played(&card, "played"), json::num(0));
        remove(&dir);
    }

    #[test]
    fn every_second_added_random_game_runs_pawns_in_both_colors() {
        for random_only in [false, true] {
            for only in [None, Some(true), Some(false)] {
                let added = (40..72).map(|n| (n, pairing(n, only, random_only)));
                let random: Vec<_> = added.filter(|a| !a.1 .0).collect();
                let pawns = random.iter().filter(|a| pawn_game(a.0, random_only));
                let white = pawns.clone().filter(|a| a.1 .1).count();
                assert_eq!(pawns.clone().count() * 2, random.len());
                let expected = only.map(|w| usize::from(w) * pawns.clone().count());
                assert_eq!(white, expected.unwrap_or(random.len() / 4));
                // As many eager games as other ones give way to them.
                assert_eq!(pawns.filter(|a| eager(a.0)).count() * 4, random.len());
            }
        }
    }

    #[test]
    fn every_second_random_game_is_eager_whatever_the_engine() {
        for random_only in [false, true] {
            let numbers = (0..32).filter(|&n| !pairing(n, None, random_only).0);
            let numbers: Vec<usize> = numbers.collect();
            for white in [false, true] {
                let of_color = numbers
                    .iter()
                    .filter(|&&n| pairing(n, None, random_only).1 == white);
                let (eager_ones, pure): (Vec<usize>, Vec<usize>) =
                    of_color.partition(|&&n| eager(n));
                assert_eq!(eager_ones.len(), pure.len());
            }
        }
    }

    /// The stand-in engine that cannot be set up, and a test folder that asks
    /// for an en passant capture by the opponent, which only games can then show.
    fn stand_in(name: &str) -> (std::path::PathBuf, String) {
        let moves = "e2e4 a7a6 e4e5 d7d5 e5d6";
        let file = format!(
            "test par-1\ncondition Par 1\nkind opponent-en-passant\nexpect move\nmoves {moves}\n\n"
        );
        let fake = format!("{}/fakes/fake.py", env!("CARGO_MANIFEST_DIR"));
        let command = format!("python3 -I -B \"{fake}\" no-setup");
        (folder(name, &[("par.txt", file)]), command)
    }

    /// The kind of each game, and its moves.
    fn records(out: &Path, played: usize) -> Vec<(String, String)> {
        (0..played)
            .map(|n| {
                let path = out.join("records").join(format!("{}.txt", games::id(n)));
                let text = std::fs::read_to_string(path).unwrap();
                let line = |end: &str, start: &str| {
                    let mut lines = text.lines().rev();
                    let found = lines.find(|l| l.ends_with(end) && l.starts_with(start));
                    found.unwrap_or_default().to_string()
                };
                (line(" game", ""), line("", "moves "))
            })
            .collect()
    }

    #[test]
    fn the_first_games_are_the_same_move_for_move() {
        let (dir, command) = stand_in("first");
        run_games(&dir, "out", &command, 4, false, (20, 44));
        let games = records(&dir.join("out"), 40);
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        for (kind, moves) in &games {
            assert!(kind == "plain game" || kind == "random game", "{kind}");
            for byte in moves.bytes() {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
            }
        }
        assert_eq!(
            hash, 12_773_422_779_618_064_427,
            "the moves of the first games"
        );
        remove(&dir);
    }

    #[test]
    fn added_games_run_pawns_for_a_missing_en_passant_capture() {
        let (dir, command) = stand_in("pawns");
        let card = |jobs: usize| {
            let out = format!("out-{jobs}");
            let (_, card) = run_games(&dir, &out, &command, jobs, false, (2, 8));
            let Some(Value::Arr(kinds)) = card.get("games").unwrap().get("kinds") else {
                panic!("no kinds");
            };
            assert!(kinds.contains(&json::str("opponent-en-passant")));
            let count = played(&card, "played").to_text().trim().parse().unwrap();
            let games = records(&dir.join(out), count);
            assert!(games[..4].iter().all(|g| g.0 != "pawn game"));
            assert!(games[4..].iter().any(|g| g.0 == "pawn game"));
            games
        };
        let one = card(1);
        let promoted =
            |g: &(String, String)| g.0 == "pawn game" && g.1.split(' ').any(|m| m.len() == 5);
        assert!(one.iter().any(promoted));
        assert_eq!(card(4), one);
        remove(&dir);
    }
}
