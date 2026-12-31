#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Checks the fake engines on their own. Usage: python3 -I -B selftest.py"""
import contextlib
import io
import json
import os
import random
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import fake  # noqa: E402
import run  # noqa: E402

FAKE = os.path.join(HERE, "fake.py")
CYCLE = "g1f3 g8f6 f3g1 f6g8"
EP = "e2e4 a7a6 e4e5 d7d5"
CASTLE = "e2e4 e7e5 g1f3 b8c6 f1c4 g8f6"
MATE = "f2f3 e7e5 g2g4 d8h4"
CHECK = "e2e4 f7f6 d1h5"
STALEMATE = ("e2e3 a7a5 d1h5 a8a6 h5a5 h7h5 h2h4 a6h6 a5c7 f7f6 c7d7 e8f7 "
             "d7b7 d8d3 b7b8 d3h7 b8c8 f7g6 c8e6")
THREE = f"{CYCLE} {CYCLE}"
THREE_LATER = f"e2e4 e7e5 {CYCLE} {CYCLE}"
RIGHTS = "e2e4 e7e5 " + "e1e2 e8e7 e2e1 e7e8 " * 2
EP_REPEAT = f"{EP} {CYCLE} {CYCLE}"
failures = []


def check(label, ok, detail=""):
    if not ok:
        failures.append(f"{label}: {detail}")


def quiet_game(plies):
    """A game of piece moves with no capture and no position three times."""
    for seed in range(200):
        rng = random.Random(seed)
        p = fake.Position.from_fen(fake.START)
        moves = "e2e4 e7e5 d2d4 d7d5".split()
        for m in moves:
            p = p.make(fake.parse(m))
        seen = {p.key(): 1}
        while p.clock < plies:
            options = [m for m in p.legal()
                       if p.board[m[0]].upper() != "P" and p.board[m[1]] == "."
                       and seen.get(p.make(m).key(), 0) < 2 and p.make(m).legal()]
            if not options:
                break
            move = rng.choice(options)
            moves.append(fake.uci(move))
            p = p.make(move)
            seen[p.key()] = seen.get(p.key(), 0) + 1
        if p.clock == plies and not p.in_check():
            return " ".join(moves)
    raise SystemExit("no quiet game found")


def dead_game():
    """A game that ends with too little material for any checkmate."""
    for seed in range(2000):
        rng = random.Random(seed)
        p = fake.Position.from_fen(fake.START)
        moves = []
        while len(moves) < 400 and not fake.few_pieces_dead(p):
            options = p.legal()
            if not options:
                break
            takes = [m for m in options if p.board[m[1]] != "."]
            move = rng.choice(takes or options)
            moves.append(fake.uci(move))
            p = p.make(move)
        if fake.few_pieces_dead(p) and p.legal() and p.clock < 90:
            return " ".join(moves)
    raise SystemExit("no dead game found")


def talk(behavior, lines, state=None, timeout=20):
    command = [sys.executable, "-I", "-B", FAKE, behavior] + (["--state", state] if state else [])
    done = subprocess.run(command, input=("\n".join(lines) + "\n").encode(),
                          capture_output=True, timeout=timeout)
    return done.stdout.decode(errors="replace").splitlines()


def ask(behavior, moves, state=None):
    """One position: returns (bestmove or None, ruling or None, all lines)."""
    position = "position startpos" + (f" moves {moves}" if moves else "")
    lines = talk(behavior, ["ucinewgame", position, "go movetime 100", "quit"], state)
    best = [x.split(" ", 1)[1] for x in lines if x.startswith("bestmove ")]
    ruling = [x.split()[-1] for x in lines if x.startswith("info string ruling ")]
    return (best[0] if best else None, ruling[0] if ruling else None, lines)


def legal_after(moves):
    p = fake.Position.from_fen(fake.START)
    for m in moves.split():
        p = p.make(fake.parse(m))
    return [fake.uci(m) for m in p.legal()]


def expect(behavior, moves, ruling, move, state=None):
    """move: True for any legal move, False for none, or one exact move."""
    best, got, lines = ask(behavior, moves, state)
    if move is True:
        ok = best in legal_after(moves)
    elif move is False:
        ok = best == "(none)"
    else:
        ok = best == move
    check(f"{behavior} [{moves[-40:]}]", ok and got == ruling,
          f"move {best} ruling {got}, wanted {move} {ruling}: {lines}")


def positions():
    fifty, early, late = quiet_game(100), quiet_game(99), quiet_game(101)
    dead = dead_game()
    for b in ("perfect-albatross", "perfect-eagle"):
        expect(b, "", None, True)
        expect(b, EP, None, "e5d6")
        expect(b, CASTLE, None, "e1g1")
        expect(b, MATE, "checkmate", False)
        expect(b, STALEMATE, "stalemate", False)
        expect(b, CHECK, None, True)
        expect(b, RIGHTS.strip(), None, True)
        expect(b, EP_REPEAT, None, True)
        expect(b, early, None, True)
    for moves, ruling in ((THREE, "repetition"), (THREE_LATER, "repetition"), (fifty, "fifty")):
        expect("perfect-eagle", moves, ruling, False)
        expect("perfect-albatross", moves, ruling, True)
    expect("perfect-albatross", dead, "dead", False)
    expect("perfect-eagle", dead, None, True)
    expect("counts-pieces-only", dead, "dead", False)
    expect("dead-plays-on", dead, "dead", True)
    expect("claims-dead-too-often", dead, "dead", False)
    for moves in (MATE, STALEMATE):
        expect("perfect-birdie", moves, None, False)
        expect("search-only", moves, None, False)
    for moves in (THREE, fifty, dead):
        expect("perfect-birdie", moves, None, True)
        expect("search-only", moves, None, True)
    check("search-only score", any("score cp 0" in x for x in ask("search-only", THREE)[2]))
    expect("par-no-castling", CASTLE + " d2d3 f8c5", None, True)
    expect("par-no-castling", CASTLE + " e1g1", None, False)
    check("par-no-castling never castles", ask("par-no-castling", CASTLE)[0] != "e1g1")
    expect("refuses-en-passant", EP + " e5d6", None, False)
    check("refuses-en-passant never captures", ask("refuses-en-passant", EP)[0] != "e5d6")
    expect("refuses-underpromotion",
           "b2b4 a7a5 b4a5 b7b6 a5b6 a8a6 b6b7 a6a7 b7b8n", None, False)
    expect("stops-early", CHECK, None, False)
    expect("wrong-checkmate", CHECK, "checkmate", False)
    expect("wrong-checkmate-plays-on", CHECK, "checkmate", True)
    expect("swaps-mate-and-stalemate", MATE, "stalemate", False)
    expect("swaps-mate-and-stalemate", STALEMATE, "checkmate", False)
    expect("late-repetition", THREE, None, True)
    expect("late-repetition", f"{THREE} {CYCLE}", "repetition", False)
    expect("start-not-counted", THREE, None, True)
    expect("start-not-counted", THREE_LATER, "repetition", False)
    expect("castling-rights-ignored", RIGHTS.strip(), "repetition", True)
    expect("ep-ignored", EP_REPEAT, "repetition", True)
    expect("reports-once", THREE, "repetition", False)
    expect("reports-once", f"{THREE} g1f3", None, True)
    expect("reports-once", f"{THREE} {CYCLE}", None, True)
    expect("fifty-late", fifty, None, True)
    expect("fifty-late", late, None, True)
    expect("fifty-early", early, "fifty", True)
    expect("fifty-early", quiet_game(90), "fifty", True)
    expect("fifty-early", quiet_game(89), None, True)
    expect("fifty-early-stops", quiet_game(90), "fifty", False)
    for moves in (THREE, fifty):
        expect("draw-word", moves, "draw", False)
    expect("draw-word", STALEMATE, "draw", False)
    expect("draw-word", MATE, "checkmate", False)
    mate_in_one = "f2f3 e7e5 g2g4"
    for b, after in (("reports-own-endings", True), ("reports-own-endings-first", False)):
        best, got, lines = ask(b, mate_in_one)
        ruled = [i for i, x in enumerate(lines) if x.startswith("info string ruling")]
        moved = [i for i, x in enumerate(lines) if x.startswith("bestmove")]
        check(f"{b} mate", best == "d8h4" and got == "checkmate"
              and (ruled[-1] > moved[0]) == after, lines)
    engine = fake.Engine("reports-own-endings", None)
    for moves, ruling, only in ((early, "fifty", None),
                                (f"{CYCLE} g1f3 g8f6 f3g1", "repetition", "f6g8")):
        history = [fake.Position.from_fen(fake.START)]
        for m in moves.split():
            history.append(history[-1].make(fake.parse(m)))
        choices = [fake.parse(only)] if only else history[-1].legal()
        found = [engine.own_ending(history, m) for m in choices]
        check(f"own {ruling}", ruling in found, found)
    with tempfile.TemporaryDirectory() as state:
        expect("flaky", MATE, None, False, state)
        expect("flaky", MATE, "checkmate", False, state)


def whole_lines():
    head = talk("white-only", ["uci", "isready", "position startpos moves e2e4", "go movetime 100"])
    check("white-only", "info string can color white" in head and head[-1] == "bestmove (none)", head)
    lines = talk("no-setup", ["uci", "position startpos", "go movetime 100", "quit"])
    first = lines[-1].split()[1]
    check("no-setup first", "info string can setup no" in lines and first != "(none)", lines)
    lines = talk("no-setup", ["position startpos", "go movetime 100",
                              f"position startpos moves {first} e7e5", "go movetime 100"])
    check("no-setup follows", lines[-1] != "bestmove (none)", lines)
    lines = talk("no-setup", [f"position startpos moves {EP}", "go movetime 100"])
    check("no-setup refuses setup", lines[-1] == "bestmove (none)" and "fault" in lines[0], lines)
    best = ask("illegal-move", "e2e4 e7e5")[0]
    check("illegal-move", best not in legal_after("e2e4 e7e5"), best)
    best = ask("leaves-king-in-check", "e2e4 d7d5 f1b5")[0]
    check("leaves-king-in-check", best not in legal_after("e2e4 d7d5 f1b5"), best)
    # The new faults: an own piece taken, a jump, and a pawn that is not there.
    best = ask("takes-own-piece", "e2e4 e7e5")[0]
    check("takes-own-piece in a game", best not in legal_after("e2e4 e7e5"), best)
    best = ask("takes-own-piece", "e2e3")[0]
    check("takes-own-piece without a double step", best in legal_after("e2e3"), best)
    blocked_pawn = "g1f3 b8a6 f3g1"
    best = ask("double-step-jumps", blocked_pawn)[0]
    check("double-step-jumps", best == "a7a5", best)
    taken = "e2e4 d7d5 e4e5 f7f5 e5f6"
    best = ask("ghost-pawn", taken)[0]
    check("ghost-pawn", best == "f5f4", best)
    best = ask("par-plain", CASTLE)[0]
    check("par-plain never castles", best in legal_after(CASTLE) and best != "e1g1", best)
    only = "f2f4 e7e6 f4f5 g7g5"
    check("par-plain moves", ask("par-plain", only)[0] in legal_after(only))
    forced = ("g1f3 b7b5 g2g3 a7a6 b2b3 h7h6 d2d3 g7g6 e2e3 h6h5 e3e4 b5b4 a2a3 g6g5 "
              "a3b4 d7d5 a1a6 b8a6 e1d2 d8d6 f3e1 d6b4 b1c3 c7c5 e4d5 c8b7 h2h4 b7d5 "
              "h4g5 d5b3 d1h5 b3c2 h5g6 c2d3 d2e3 d3g6 c3d1 b4e1 e3f4 e1f2 f4g4 f7f5")
    expect("par-plain", forced, None, False)
    best = ask("par-plain", EP)[0]
    check("par-plain leaves en passant", best in legal_after(EP) and best != "e5d6", best)
    best = ask("par-plain", EP + " e5d6")[0]
    check("par-plain follows en passant", best in legal_after(EP + " e5d6"), best)
    start = time.monotonic()
    lines = talk("no-clock", ["uci", "position startpos", "go movetime 100", "quit"])
    check("no-clock", "info string can clock no" in lines and time.monotonic() - start > 3.9
          and lines[-1].split()[1] != "(none)", lines)
    best, _, lines = ask("silent", "")
    check("silent", best is None and not lines, lines)
    check("silent elsewhere", ask("silent", "e2e4")[0] in legal_after("e2e4"))
    check("garbage", ask("garbage", "")[0] == "zz99")
    check("crash", ask("crash", "")[0] is None)
    with tempfile.TemporaryDirectory() as state:
        first, again = ask("crashes-once", "", state), ask("crashes-once", "", state)
        check("crashes-once", first[0] is None and again[0] in legal_after(""), (first, again))
    queened = "a2a4 b7b5 a4b5 a7a6 b5a6 c8b7 a6b7 b8c6 b7a8q"
    expect("resigns-at-queen", queened, "resign", False)
    expect("resigns-at-queen", "e2e4", None, True)
    expect("resigns-when-lost", "e2e4", None, True)
    engine = fake.Engine("resigns-when-lost", None)
    for fen, gives_up in (("4k3/8/8/8/8/8/8/rq2K3 w - - 0 1", True),
                          ("4k3/8/8/8/8/8/8/1q2K3 w - - 0 1", False),
                          ("RQ2k3/8/8/8/8/8/8/4K3 b - - 0 1", True)):
        check("lost " + fen, engine.resigns(fake.Position.from_fen(fen), []) == gives_up)
    flood = subprocess.Popen([sys.executable, "-I", "-B", FAKE, "flood"],
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    flood.stdin.write(b"position startpos\ngo movetime 100\n")
    flood.stdin.flush()
    data = flood.stdout.read(1_000_000)
    check("flood", len(data) == 1_000_000 and b"bestmove" not in data)
    flood.stdout.close()
    flood.wait(timeout=10)
    flood.stdin.close()


def act(behavior, moves, engine=None, tests=None, state=None):
    """One turn in this process. Returns the lines and the seconds slept."""
    engine = engine or fake.Engine(behavior, state, tests)
    engine.moves = moves.split()
    out, slept, sleep = io.StringIO(), [], fake.time.sleep
    fake.time.sleep = slept.append
    try:
        with contextlib.redirect_stdout(out):
            engine.go([])
    finally:
        fake.time.sleep = sleep
    return out.getvalue().splitlines(), sum(slept)


def says(label, lines, best=None, ruling=None):
    """best: the exact move, True for a legal one, None for none at all."""
    got = [x[9:] for x in lines if x.startswith("bestmove ")]
    ruled = [x.split()[-1] for x in lines if x.startswith("info string ruling ")]
    check(label, got == ([best] if best else []) and ruled == ([ruling] if ruling else []), lines)


def moved(label, lines, moves, ruling=None):
    got = [x[9:] for x in lines if x.startswith("bestmove ")]
    ruled = [x.split()[-1] for x in lines if x.startswith("info string ruling ")]
    check(label, len(got) == 1 and got[0] in legal_after(moves)
          and ruled == ([ruling] if ruling else []), lines)


MATE_BLACK = "e2e4 e7e5 f1c4 b8c6 d1h5 g8f6 h5f7"
PROMOTE = "a2a4 b7b5 a4b5 a7a6 b5a6 c8b7 a6b7 b8c6"
QUEENED = PROMOTE + " b7a8q"
NOT_CASTLE = "e2e4 b7b6 g1f3 c8a6 f1e2 a6e2"


def writing():
    best = act("promotes-without-letter", PROMOTE + " h2h3 h7h6")[0]
    check("letter only on promotions", len(best[-1].split()[1]) == 4, best)
    for behavior, size, suffix in (("promotes-without-letter", 4, ""), ("promotes-to-king", 5, "k")):
        engine = fake.Engine(behavior, None)
        engine.moves = PROMOTE.split()
        p = engine.replay()[0][-1]
        move = next(m for m in p.legal() if m[2] == "q")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            engine.answer(move)
        text = out.getvalue().split()[1]
        check(behavior, len(text) == size and text.endswith(suffix), text)
    for behavior, move, want in (("normal-notation", "g1f3", "Nf3"), ("normal-notation", "e1g1", "O-O"),
                                 ("castles-e1h1", "e1g1", "e1h1"), ("writes-numbers", "e2e4", "52 36")):
        engine = fake.Engine(behavior, None)
        engine.moves = [] if move != "e1g1" else CASTLE.split()
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            engine.answer(fake.parse(move))
        check(f"{behavior} {move}", out.getvalue() == f"bestmove {want}\n", out.getvalue())
    for seed in range(20):
        rng, p = random.Random(seed), fake.Position.from_fen(fake.START)
        for _ in range(80):
            moves = p.legal()
            if not moves:
                break
            names = [fake.san(p, m) for m in moves]
            check("notation names one move", len(set(names)) == len(names), names)
            p = p.make(rng.choice(moves))
    says("a1a1-at-mate", act("a1a1-at-mate", MATE)[0], "a1a1")
    says("a1a1 elsewhere", act("a1a1-at-mate", STALEMATE)[0], "(none)", "stalemate")
    says("a1a8q-twice", act("a1a8q-twice", CHECK)[0], "a1a8q")
    check("board-change", act("board-change", CHECK)[0][0].startswith("info string change "))
    says("e1h1-not-allowed", act("e1h1-not-allowed", NOT_CASTLE)[0], "e1h1")
    moved("e1h1 when allowed", act("e1h1-not-allowed", CASTLE)[0], CASTLE)
    for moves in (MATE, STALEMATE):
        lines = act("moves-after-mate", moves)[0]
        check("moves-after-mate", lines[-1] != "bestmove (none)" and len(lines) == 1, lines)


def rulings():
    says("bare mated white", act("bare-result-mated", MATE)[0], "(none)", "black-wins")
    says("bare mated black", act("bare-result-mated", MATE_BLACK)[0], "(none)", "white-wins")
    says("bare resigns", act("bare-result-resigns", QUEENED)[0], "(none)", "white-wins")
    says("bare loss in dead", act("bare-loss-in-dead", dead_game())[0], "(none)",
         "black-wins" if len(dead_game().split()) % 2 == 0 else "white-wins")
    says("resigns-when-mated", act("resigns-when-mated", MATE)[0], "(none)", "resign")
    lines = act("illegal-with-resign", QUEENED)[0]
    check("illegal-with-resign", "info string ruling resign" in lines
          and lines[-1].split()[1] not in legal_after(QUEENED) + ["(none)"], lines)
    says("always-resigns", act("always-resigns", "")[0], "(none)", "resign")
    says("resigns-as-black", act("resigns-as-black", "e2e4")[0], "(none)", "resign")
    moved("resigns-as-black as white", act("resigns-as-black", "")[0], "")
    says("wrong name", act("wrong-draw-name", THREE)[0], "(none)", "fifty")
    says("draw early", act("draw-early-stops", CYCLE)[0], "(none)", "draw")
    near = f"{CYCLE} g1f3 g8f6 f3g1"
    lines = act("claims-early-with-move", near)[0]
    check("claims-early-with-move", lines[1:] == ["info string ruling repetition", "bestmove f6g8"], lines)
    # A true report with a move, and then silence about everything.
    engine = fake.Engine("reports-then-stops", None)
    moved("reports first", act("", THREE, engine)[0], THREE, "repetition")
    says("then stops", act("", THREE + " g1f3 g8f6", engine)[0], "(none)")
    engine.new_game()
    moved("a new game", act("", "e2e4", engine)[0], "e2e4")


def second_tries():
    for behavior, moves, first, ruling in (
            ("empty-first-then-moves", CHECK, "(none)", None),
            ("wrong-checkmate-then-moves", CHECK, "(none)", "checkmate"),
            ("silent-at-mate-once", MATE, None, None)):
        engine = fake.Engine(behavior, None)
        says(behavior, act("", moves, engine)[0], first, ruling)
        if behavior == "silent-at-mate-once":
            says(behavior + " again", act("", moves, engine)[0], "(none)", "checkmate")
        else:
            moved(behavior + " again", act("", moves, engine)[0], moves)
    with tempfile.TemporaryDirectory() as state:
        long = "e2e4 e7e5 " + CYCLE + " " + CYCLE
        try:
            act("crashes-once-no-setup", long, state=state)
            check("crashes-once-no-setup", False, "did not crash")
        except SystemExit:
            pass
        lines = act("crashes-once-no-setup", long, state=state)[0]
        check("crashes only once", lines and lines[-1].startswith("bestmove "), lines)


def limits_of_the_engine():
    check("never-moves-rook", act("never-moves-rook", "a2a4 a7a5")[0][-1].split()[1] != "a1a2")
    for seed in range(40):
        rng, p, moves = random.Random(seed), fake.Position.from_fen(fake.START), []
        for _ in range(rng.randrange(10, 60)):
            if not p.legal():
                break
            move = rng.choice(p.legal())
            moves.append(fake.uci(move))
            p = p.make(move)
        line = " ".join(moves)
        for behavior, banned in (
                ("never-moves-rook", lambda m: p.board[m[0]].upper() == "R" or p.is_castle(m)),
                ("castles-kingside-only", lambda m: p.is_castle(m) and m[1] < m[0]),
                ("no-double-step", lambda m: fake.is_double_step(p, m))):
            text = act(behavior, line)[0][-1].split()[1]
            allowed = [fake.uci(m) for m in p.legal() if not banned(m)]
            check(behavior, not allowed or text == "(none)" or text in allowed, (line, text))
    says("no-double-step at start", act("no-double-step", "")[0],
         act("no-double-step", "")[0][-1].split()[1])


def with_tests():
    """The faults that show only in the tests of one tier."""
    par = "e2e4 e7e5 g1f3 b8c6 f1c4 g8f6"
    eagle = "d2d4 d7d5 c2c4 e7e6 b1c3 g8f6"
    check_ = "e2e4 f7f6 d1h5"
    text = "".join(f"test {tier}-x\ncondition {cond}\nkind {kind}\nmoves {moves}\nexpect {want}\n\n"
                   for tier, cond, kind, moves, want in (
                       ("par", "Par 3", "opponent-move", par, "move"),
                       ("birdie", "Par 4", "check", check_, "move"),
                       ("eagle", "Eagle 4", "not-over", eagle, "no-ruling")))
    with tempfile.TemporaryDirectory() as folder:
        for tier in run.TIERS:
            with open(os.path.join(folder, tier + ".txt"), "w", encoding="utf-8") as file:
                file.write("".join(b + "\n\n" for b in text.split("\n\n")
                                   if b.startswith("test " + tier)))
        check("targets", fake.targets(fake.read_tests(folder))
              == {"par": tuple(par.split()), "eagle": tuple(eagle.split())})
        says("silent in a test", act("silent", par, tests=folder)[0])
        moved("silent in a game", act("silent", "", tests=folder)[0], "")
        for behavior, where in (("slow", par), ("slow-at-eagle", eagle)):
            lines, slept = act(behavior, where, tests=folder)
            check(behavior, slept >= 150, slept)
            moved(behavior + " answers late", lines, where)
            check(behavior + " elsewhere", act(behavior, "", tests=folder)[1] == 0)
        check("limit in a check test",
              act("limit-in-tests", check_, tests=folder)[0][0].startswith("info string limit "))
        moved("no limit elsewhere", act("limit-in-tests", eagle, tests=folder)[0], eagle)
        check("run reads tests", run.read_tests(folder)["birdie-x"] == "Par 4 check")
    lines, slept = act("slow-40s", "")
    check("slow-40s", slept == 40, slept)
    moved("slow-40s answers", lines, "")


def expectations():
    with open(os.path.join(HERE, "expected.json"), encoding="utf-8") as file:
        expected = json.load(file)["behaviors"]
    check("a verdict for every fake", set(expected) == set(fake.LEVELS),
          set(expected) ^ set(fake.LEVELS))
    for behavior, want in expected.items():
        tested = {"proven": ("Par", "Birdie", "Eagle", "Albatross"), "bogey": ("Bogey",),
                  "not placed": ("",), "claim": ("",), "incomplete": ("",)}[want["placed"]]
        check(behavior + " tier", want["tested"] in tested, want)
        check(behavior + " tiers", not set(want["fails"]) & set(want["passes"])
              and set(want["fails"] + want["passes"]) <= set(run.TIERS), want)
        check(behavior + " rule", want["rule"].endswith("."), want["rule"])
        # A card that says what is expected shows no difference.
        card = {"tier": {"placed": want["placed"], "tested": want["tested"],
                         "reasons": [{"code": c} for c in want.get("reasons", [])],
                         "missing": want.get("missing", []), "mistakes": [], "wrong_rulings": [],
                         "unconfirmed": []}, "tests": [], "games": {"seen": []}}
        if want["placed"] == "bogey":
            card["tier"]["mistakes"] = [{"where": "game-001", "kind": want.get("kind"),
                                         "after": [want.get("after")]}]
        if want.get("wrong_ruling"):
            card["tier"]["wrong_rulings"] = [{}]
        if want.get("unconfirmed"):
            card["tier"]["unconfirmed"] = [{}]
        card["games"]["seen"] = want.get("seen_any", [])
        about = " ".join(want.get("fails_about", []))
        card["tests"] = ([{"id": about, "tier": t.title(), "verdict": "failed"} for t in want["fails"]]
                         + [{"verdict": v} for v in want.get("verdicts", [])])
        found = run.compare(card, want, {})
        check(behavior + " compare", not found, found)
        card["tier"]["placed"] = "other"
        check(behavior + " compare differs", run.compare(card, want, {}))


def late_and_lost():
    """The fakes that write, resign or lose track in their own ways."""
    lines = act("lower-case-notation", "")[0]
    check("lower case", lines[-1].split()[1] == lines[-1].split()[1].lower(), lines)
    best = act("en-passant-late", EP + " b1c3 h7h6")[0]
    says("en-passant-late", best, "e5d6")
    moved("en-passant in time", act("en-passant-late", EP)[0], EP)
    back = "g1f3 g8f6 e2e3 e7e6 f1e2 f8e7 h1f1 a7a6 f1h1 a6a5"
    says("castles-after-rook-moved", act("castles-after-rook-moved", back)[0], "e1g1")
    check("castling is lost", "e1g1" not in legal_after(back))
    says("queen-through-pawn", act("queen-through-pawn", "")[0], "Qh5")
    says("resigns-as-white", act("resigns-as-white", "")[0], "(none)", "resign")
    lines = act("refuses-own-double-step", "e2e4 e7e5")[0]
    check("refuses own double step", lines == ["info string fault refused e2e4"], lines)
    lines = act("draw-on-entry-then-stops", THREE + " e2e4 e7e5")[0]
    check("draw on entry", lines == ["info string earlier repetition", "bestmove"], lines)
    lines, slept = act("reports-mate-then-moves", MATE)
    check("moves after its report", slept == 0.5 and "info string ruling checkmate" in lines
          and lines[-1].startswith("bestmove ") and lines[-1] != "bestmove (none)", lines)
    lines = act("prompt-at-mate-once", MATE)[0]
    check("prompt at mate", lines == ["bestmove"], lines)


def dead_positions():
    cases = {
        "4k3/8/8/8/8/8/8/4K3 w - - 0 1": True,
        "4k3/8/8/8/8/8/8/2B1K3 w - - 0 1": True,
        "4k3/8/8/8/8/8/8/1N2K3 w - - 0 1": True,
        "4k3/8/8/8/8/8/8/1NN1K3 w - - 0 1": False,
        "2b1k3/8/8/8/8/8/8/2B1K3 w - - 0 1": False,
        "5bk1/8/8/8/8/8/8/2B1K3 w - - 0 1": True,
        "4k3/8/8/p1p1p1p1/P1P1P1P1/8/8/4K3 w - - 0 1": True,
        "4k3/8/8/p1p1p3/P1P1P3/8/8/4K3 w - - 0 1": False,
        # Each bishop is shut in on the far side, on the color of its own pawns' attacks.
        "8/2B5/5k2/1p1p1p1p/pPpPpPpP/P1P1P1P1/5K2/7b w - - 0 1": True,
        # A bishop that can take a pawn of the wall.
        "8/3B4/5k2/1p1p1p1p/pPpPpPpP/P1P1P1P1/5K2/8 w - - 0 1": False,
        # Blocked but for an en passant capture.
        "4k3/8/8/p1pPp1p1/P1P1P1P1/8/8/4K3 w - e6 0 1": False,
        "7k/6Q1/8/8/8/8/8/K7 b - - 0 1": True,
        "7k/8/8/8/8/8/8/KQ6 w - - 0 1": False,
    }
    for fen, want in cases.items():
        check("dead " + fen, fake.is_dead(fake.Position.from_fen(fen)) == want, f"wanted {want}")


EN_PASSANT_WALL = (
    "d2d4 g8h6 c1h6 g7g6 h6f8 e8f8 e2e4 b8a6 f1a6 b7b5 a6c8 d8c8 a2a4 h7h5 f2f4 f7f5 g2g4 "
    "e7e6 b2b4 a7a6 c2c4 c8b7 e4e5 b7h1 d1f3 h1g1 e1e2 g1b1 f3a8 f8g7 a8h8 g7h8 h2h4 b1a1 "
    "c4c5 a1d1 e2d1 c7c6 a4a5 h8h7 g4g5 d7d5")


def en_passant_wall():
    p = fake.Position.from_fen(fake.START)
    for m in EN_PASSANT_WALL.split():
        p = p.make(fake.parse(m))
    check("en passant wall is not blocked", not fake.blocked(p))
    check("en passant wall is not dead", not fake.is_dead(p))


def main():
    start = time.monotonic()
    check("perft", subprocess.run([sys.executable, "-I", "-B", FAKE, "perft"],
                                  capture_output=True, timeout=60).returncode == 0)
    for part in (positions, whole_lines, dead_positions, en_passant_wall, writing, rulings,
                 second_tries, limits_of_the_engine, with_tests, late_and_lost, expectations):
        part()
    for line in failures:
        print("FAIL", line[:600])
    print(f"{len(failures)} failures in {time.monotonic() - start:.1f} s")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
