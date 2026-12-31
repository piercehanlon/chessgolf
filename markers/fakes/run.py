#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Runs a marker against every fake engine and compares with expected.json.

Usage: python3 -I -B run.py MARKER TEST_FOLDER [--args TEMPLATE] [--only NAME ...]
                        [--part I/N] [--jobs N] [--marker-jobs N] [--games N]
                        [--timeout SECONDS] [--out FOLDER] [--answer-limit SECONDS]

For each fake, an engine file is written and the marker is started with the
arguments in TEMPLATE, by default those of `marker check`. The fields {engine},
{name}, {command}, {tests}, {games}, {jobs} and {out} are filled in. The scorecard
is the JSON file under {out} that holds the engine's name; its fields are those of
FORMATS.md section 6. --part 2/3 runs the second third of the fakes, so that the
parts can run side by side.
A fake whose entry in expected.json has "games" is run with that many instead of
--games, when what it shows needs a longer run. Where an entry gives "reasons" or "missing", the scorecard
must hold exactly those.
--answer-limit tries the marker with a shorter limit for each answer than the 60
seconds of the rules. The fakes scale their waiting times with it, so that the
verdicts stay the same.
The exit status is 0 only when every verdict is the expected one.
"""
import argparse
import concurrent.futures
import hashlib
import json
import os
import shlex
import signal
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fake  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
FAKE = os.path.join(HERE, "fake.py")
TIERS = ["par", "birdie", "eagle", "albatross"]
TEMPLATE = ("check --driver {command} --tests-dir {tests} --games {games} --out {out} "
            "--engine {engine} --jobs {jobs}")


def read_tests(folder):
    """Maps each test id to its condition, kind and description."""
    tests = {}
    for tier in TIERS:
        current = None
        with open(os.path.join(folder, tier + ".txt"), encoding="utf-8") as file:
            for line in file:
                key, _, value = line.strip().partition(" ")
                if key == "test":
                    current = value
                    tests[current] = []
                elif key in ("condition", "rule", "kind", "about") and current:
                    tests[current].append(value)
    return {name: " ".join(words) for name, words in tests.items()}


def engine_file(folder, behavior, command):
    with open(FAKE, "rb") as file:
        digest = hashlib.sha256(file.read()).hexdigest()
    fields = [
        ("format", "1"), ("name", behavior), ("title", "Fake " + behavior),
        ("connection", "uci"), ("source", FAKE), ("sha256", digest), ("run", command),
        ("color", "white" if behavior == "white-only" else "both"),
        ("setup", "no" if behavior in fake.NO_SETUP else "yes"),
        ("clock", "no" if behavior == "no-clock" else "yes"), ("memory", "256"), ("processes", "4"),
    ]
    path = os.path.join(folder, behavior + ".engine")
    with open(path, "w", encoding="utf-8") as file:
        file.write("".join(f"{key} = {value}\n" for key, value in fields))
    return path


def review_file(folder, behavior, condition):
    """A review whose source part says that this condition is not met."""
    with open(FAKE, "rb") as file:
        digest = hashlib.sha256(file.read()).hexdigest()
    review = {"format": 1, "engine": {"name": behavior, "sha256": digest}, "rules": [],
              "conditions": [{"condition": condition, "met": False, "where": "fake.py:1",
                              "link": "", "note": "claimed for this test"}],
              "faults": []}
    path = os.path.join(folder, behavior + ".review.json")
    with open(path, "w", encoding="utf-8") as file:
        json.dump(review, file)
    return path


def scorecard(folder, behavior):
    for root, _, names in os.walk(folder):
        for name in sorted(names):
            if name.endswith(".json"):
                try:
                    with open(os.path.join(root, name), encoding="utf-8") as file:
                        card = json.load(file)
                except (OSError, ValueError):
                    continue
                engine = card.get("engine") if isinstance(card, dict) else None
                if isinstance(engine, dict) and engine.get("name") == behavior:
                    return card
    return None


def compare(card, want, tests):
    """The differences between a scorecard and its expectation, each as
    (field, expected, found)."""
    out = []
    tier = card.get("tier") or {}
    for key in ("placed", "tested"):
        if tier.get(key) != want[key]:
            out.append(("tier." + key, repr(want[key]), repr(tier.get(key))))
    results = card.get("tests") or []
    failed = [t for t in results if t.get("verdict") == "failed"]
    for level in want["fails"] + want["passes"]:
        here = [t for t in failed if str(t.get("tier")).lower() == level]
        if level in want["fails"] and not here:
            out.append(("failed " + level + " tests", "at least one", "none"))
        if level in want["passes"] and here:
            first = f"{len(here)}, first {here[0].get('id')} '{here[0].get('answer', '')}'"
            out.append(("failed " + level + " tests", "none", first))
    for word in want.get("fails_about", []):
        if not any(word in " ".join((t.get("id", ""), tests.get(t.get("id"), ""))).lower()
                   for t in failed):
            out.append(("a failed test about", word, "none"))
    codes = sorted({str(r.get("code")) for r in tier.get("reasons") or []})
    if want.get("no_reasons") and codes:
        out.append(("tier.reasons", "none", ", ".join(codes)))
    missing = sorted(tier.get("missing") or [])
    for key, found in (("reasons", codes), ("missing", missing)):
        if key in want and sorted(want[key]) != found:
            out.append(("tier." + key, ", ".join(want[key]) or "none", ", ".join(found) or "none"))

    mistakes = tier.get("mistakes") or []
    shown = "; ".join(f"{m.get('where')} {m.get('move')} {m.get('kind')}" for m in mistakes[:2])
    shown = shown or "none"
    if want["placed"] != "bogey" and mistakes:
        out.append(("tier.mistakes", "none", shown))
    kind = want.get("kind")
    if kind and not any(m.get("kind") == kind for m in mistakes):
        out.append(("mistake of kind", kind, shown))
    if want.get("in_games") and not any(str(m.get("where")).startswith("game-")
                                        for m in mistakes):
        out.append(("mistake in a game", "one", shown))
    cause = want.get("after")
    if cause and not any(cause in m.get("after", []) for m in mistakes):
        out.append(("mistake after", cause, shown))
    wrong = tier.get("wrong_rulings") or []
    if want.get("wrong_ruling") and not wrong:
        out.append(("tier.wrong_rulings", "at least one", "none"))
    if want["tested"] in ("Eagle", "Albatross") and wrong:
        out.append(("tier.wrong_rulings", "none", f"{len(wrong)}, first {wrong[0]}"))
    if want.get("unconfirmed") and not tier.get("unconfirmed"):
        out.append(("tier.unconfirmed", "at least one", "none"))
    verdicts = {t.get("verdict") for t in results}
    for verdict in want.get("verdicts", []):
        if verdict not in verdicts:
            out.append(("a test verdict", verdict, "none"))
    seen = (card.get("games") or {}).get("seen") or []
    if want.get("seen_any") and not set(want["seen_any"]) & set(seen):
        out.append(("games.seen", " or ".join(want["seen_any"]), ", ".join(seen) or "none"))
    return out


def run_one(behavior, want, tests, options):
    work = os.path.join(options.out, behavior)
    out, state = os.path.join(work, "out"), os.path.join(work, "state")
    os.makedirs(out)
    os.makedirs(state)
    command = shlex.join(["python3", "-I", "-B", FAKE, behavior, "--state", state,
                          "--tests", options.tests]
                         + (["--scale", repr(options.answer_limit / 60)]
                            if options.answer_limit != 60 else []))
    fields = {"engine": engine_file(work, behavior, command), "name": behavior,
              "command": command, "tests": options.tests, "out": out,
              "games": str(want.get("games", options.games)), "jobs": str(options.marker_jobs)}
    args = [part.format(**fields) for part in shlex.split(options.args)]
    if options.answer_limit != 60:
        args += ["--answer-limit", str(options.answer_limit)]
    if want.get("review"):
        args += ["--review", review_file(work, behavior, want["review"])]
    if want.get("stop_early"):
        args += ["--stop-early", "yes"]
    start = time.monotonic()
    log = os.path.join(work, "marker.log")
    with open(log, "wb") as file:
        process = subprocess.Popen([options.marker] + args, stdin=subprocess.DEVNULL,
                                   stdout=file, stderr=subprocess.STDOUT, cwd=work,
                                   start_new_session=True)
        try:
            status = process.wait(timeout=options.timeout)
        except subprocess.TimeoutExpired:
            status = None
        finally:
            # Stops only the group that was started here, with its fake engine.
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            process.wait()
    seconds = time.monotonic() - start
    if status is None:
        return seconds, [("run", "a scorecard", f"not finished in {options.timeout} s; log {log}")]
    card = scorecard(out, behavior)
    if card is None:
        return seconds, [("run", "a scorecard", f"none, exit status {status}; log {log}")]
    return seconds, compare(card, want, tests)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("marker")
    parser.add_argument("tests")
    parser.add_argument("--args", default=TEMPLATE)
    parser.add_argument("--only", nargs="+")
    parser.add_argument("--part", help="I/N: every Nth fake, starting with the Ith")
    parser.add_argument("--jobs", type=int, default=2)
    parser.add_argument("--marker-jobs", type=int, default=1,
                        help="tests or games that each marker runs at the same time")
    parser.add_argument("--games", type=int, default=4,
                        help="plain games, and as many random ones")
    parser.add_argument("--timeout", type=float, default=1800)
    parser.add_argument("--out")
    parser.add_argument("--answer-limit", type=int, default=60,
                        help="seconds for each answer; anything but 60 is for trying out")
    options = parser.parse_args()
    options.marker = os.path.abspath(options.marker)
    options.tests = os.path.abspath(options.tests)
    options.out = os.path.abspath(options.out or tempfile.mkdtemp(prefix="fakes-"))
    with open(os.path.join(HERE, "expected.json"), encoding="utf-8") as file:
        expected = json.load(file)["behaviors"]
    names = options.only or list(expected)
    unknown = [n for n in names if n not in expected]
    if unknown:
        parser.error("unknown behavior: " + " ".join(unknown))
    if options.part:
        try:
            part, parts = (int(x) for x in options.part.split("/"))
        except ValueError:
            part, parts = 0, 0
        if not 1 <= part <= parts:
            parser.error("--part needs I/N with 1 <= I <= N")
        names = names[part - 1::parts]
    tests = read_tests(options.tests)
    print(f"{len(names)} fakes, {len(tests)} tests, records in {options.out}")
    rows = []
    with concurrent.futures.ThreadPoolExecutor(options.jobs) as pool:
        jobs = {n: pool.submit(run_one, n, expected[n], tests, options) for n in names}
        for name, job in jobs.items():
            seconds, found = job.result()
            print(f"{'DIFFERS' if found else 'ok':8}{name} ({seconds:.1f} s)", flush=True)
            rows += [(name, *row) for row in found]
    if not rows:
        print(f"all {len(names)} verdicts are as expected")
        return 0
    table = [("fake", "field", "expected", "found")] + rows
    widths = [max(len(row[i]) for row in table) for i in range(3)]
    print()
    for row in table:
        print("  ".join(row[i].ljust(widths[i]) for i in range(3)), " " + row[3][:200])
    print()
    for name in sorted({row[0] for row in rows}):
        print(f"{name}: {expected[name]['rule']}")
        if expected[name].get("depends"):
            print(f"  depends: {expected[name]['depends']}")
    print(f"FAILED: {len({r[0] for r in rows})} of {len(names)} fakes differ from expected.json")
    return 1


if __name__ == "__main__":
    sys.exit(main())
