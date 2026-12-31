#!/usr/bin/env python3
"""Checks one engine file through the driver and the sandbox.

usage: python3 -I -B check.py <driver> <engine file> [options]

With `{how}` in the engine file it names a stand-in: `{how}` is replaced by each
of ok, illegal, wrong-ruling, silence, crash and flood, and the stand-in has to
behave so. Its folder (or --dir) is copied, and its build lines run there.
Without `{how}` it is a real engine, and --dir is its run folder from build.py.
Every check runs inside isolate.sh, and what runs there is looked at in /proc.
"""

import argparse
import hashlib
import importlib.util
import os
import queue
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

sys.dont_write_bytecode = True
DRIVERS = Path(os.environ.get("CHESSGOLF_DRIVERS") or Path(__file__).resolve().parents[2])
BEHAVIOURS = ("ok", "illegal", "wrong-ruling", "silence", "crash", "flood")
DROPPED = "info string raw [driver] too much output"
# The position after `e2e4` and at the start, for an engine that takes no moves.
FENS = {
    "e2e4": "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1",
    "": "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
}
ENDS = ("bestmove", "info string fault", "info string limit", "info string change")


class Failed(Exception):
    pass


def need(condition, why):
    if not condition:
        raise Failed(why)


def build_module():
    spec = importlib.util.spec_from_file_location("build", DRIVERS / "build.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def processes():
    """{pid: (parent, start time)} of every process that has not ended."""
    found = {}
    for entry in os.listdir("/proc"):
        if entry.isdigit():
            try:
                stat = Path(f"/proc/{entry}/stat").read_text(errors="replace")
            except OSError:
                continue
            fields = stat.rpartition(")")[2].split()
            if fields[0] not in "ZX":
                found[int(entry)] = (int(fields[1]), fields[19])
    return found


def descendants(root):
    table = processes()
    found, todo = {}, [root]
    while todo:
        parent = todo.pop()
        for pid, (up, start) in table.items():
            if up == parent and pid not in found:
                found[pid] = start
                todo.append(pid)
    return found


def alive(seen):
    table = processes()
    return [pid for pid, start in seen if pid in table and table[pid][1] == start]


def gone(seen, seconds=5):
    end = time.monotonic() + seconds
    while alive(seen) and time.monotonic() < end:
        time.sleep(0.05)
    return not alive(seen)


class Driver:
    """One driver process, with the marker's side of the talk."""

    def __init__(self, setup, how, extra=()):
        engine, run = setup.prepare(how)
        self.temporary = tempfile.mkdtemp(dir=setup.work)
        command = [setup.args.driver, str(engine), "--dir", str(run), *setup.options, *extra]
        environment = dict(os.environ, TMPDIR=self.temporary, CHESSGOLF_DRIVERS=str(DRIVERS))
        self.process = subprocess.Popen(
            command, env=environment, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
        )
        self.lines, self.seen, self.born = queue.Queue(), [], set()
        threading.Thread(target=self.read, daemon=True).start()
        self.patience = setup.args.patience
        # None for an engine that is given the moves.
        self.fen = None
        if setup.get("needs") == "fen":
            self.fen = lambda moves: setup.args.fen or FENS.get(moves)

    def read(self):
        for line in self.process.stdout:
            self.lines.put(line.decode(errors="replace").rstrip("\n"))

    def send(self, line):
        try:
            self.process.stdin.write((line + "\n").encode())
            self.process.stdin.flush()
        except OSError:
            raise Failed(f"the driver left; saw {self.seen[-10:]}") from None

    def find(self, starts, seconds):
        end = time.monotonic() + seconds
        while True:
            try:
                line = self.lines.get(timeout=max(0, end - time.monotonic()))
            except queue.Empty:
                return None
            self.seen.append(line)
            if line.startswith(starts):
                return line

    def expect(self, *starts):
        line = self.find(starts, self.patience)
        need(line is not None, f"no {starts} line; saw {self.seen[-10:]}")
        return line

    def note(self):
        """Remembers every process that runs under the driver now."""
        found = descendants(self.process.pid)
        self.born.update(found.items())
        return found

    def start(self):
        self.send("uci")
        line = self.expect("uciok", "info string fault", "info string limit")
        need(line == "uciok", line)
        self.send("isready")
        line = self.expect("readyok", "info string fault", "info string limit")
        need(line == "readyok", f"{line}; saw {self.seen[-10:]}")
        self.send("ucinewgame")
        self.note()

    def ask(self, moves):
        if self.fen:
            need(self.fen(moves), "give the position after --moves with --fen")
            self.send(f"position fen {self.fen(moves)}")
        else:
            self.send("position startpos" + (f" moves {moves}" if moves else ""))
        self.send("go movetime 500")

    def turn(self):
        return self.expect(*ENDS)

    def quit(self):
        """Ends the driver, and checks that nothing is left of it."""
        self.note()
        self.send("quit")
        try:
            self.process.wait(timeout=20)
        except subprocess.TimeoutExpired:
            raise Failed("the driver did not leave") from None
        need(gone(self.born), f"still running: {alive(self.born)}")
        need(not os.listdir(self.temporary), "a copy of the run folder was left")

    def close(self):
        if self.process.poll() is None:
            self.send_quietly("quit")
            try:
                self.process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                # The sandbox dies with its parent.
                self.process.kill()
                self.process.wait()

    def send_quietly(self, line):
        try:
            self.send(line)
        except Failed:
            pass


class Setup:
    def __init__(self, args, work):
        self.args, self.work = args, work
        self.text = args.engine.read_text(encoding="utf-8")
        self.stand_in = "{how}" in self.text
        self.options = []
        for name in ("ro", "path", "setenv"):
            for value in getattr(args, name):
                self.options += [f"--{name}", value]
        self.prepared = {}
        self.build = build_module()
        engine, _ = self.write("ok")
        self.settings, _ = self.build.read_engine(engine, DRIVERS / "families")

    def get(self, key, default=None):
        return self.settings.get(key, [default])[0]

    def write(self, how):
        text = self.text.replace("{how}", how)
        path = self.work / f"{how}.engine"
        path.write_text(text, encoding="utf-8")
        return path, text

    def prepare(self, how):
        """The engine file and the run folder for one behaviour."""
        if how not in self.prepared:
            path, _ = self.write(how)
            if not self.stand_in:
                run = self.args.dir
            else:
                run = self.work / f"run-{how}"
                shutil.copytree(self.args.dir or self.args.engine.resolve().parent, run)
                values, _ = self.build.read_engine(path, DRIVERS / "families")
                self.build.copy_host(values, run)
                command = ["bash", str(DRIVERS / "isolate.sh"), "--dir", str(run), "--memory", "0"]
                command += self.build.sandbox_options(values)
                for folder in self.args.ro:
                    command += ["--ro", folder]
                for folder in self.args.path:
                    command += ["--path", folder]
                for step in values.get("build", []):
                    done = subprocess.run([*command, "--", "sh", "-c", step], capture_output=True)
                    need(done.returncode == 0, f"build failed: {step}: {done.stderr[-2000:]}")
            self.prepared[how] = path, run
        return self.prepared[how]


def snapshot(folder):
    return {
        str(path.relative_to(folder)): hashlib.sha256(path.read_bytes()).hexdigest()
        for path in Path(folder).rglob("*")
        if path.is_file()
    }


def inside(setup, driver):
    """The processes of the driver that are inside the sandbox.

    A driver with nothing to wait for is ready before its sandbox is, so this
    looks again for a few seconds.
    """
    ours = os.readlink("/proc/self/ns/net")
    end = time.monotonic() + 5
    while True:
        found = []
        for pid in driver.note():
            try:
                # bwrap itself has a new namespace before the engine starts.
                if os.readlink(f"/proc/{pid}/ns/net") != ours:
                    if Path(f"/proc/{pid}/comm").read_text().strip() not in ("bwrap", "timeout"):
                        found.append(pid)
            except (FileNotFoundError, PermissionError, ProcessLookupError):
                pass
        if found or time.monotonic() > end:
            break
        time.sleep(0.05)
    need(found, "nothing runs inside the sandbox")
    return found


def check_network(setup, driver):
    for pid in inside(setup, driver):
        lines = Path(f"/proc/{pid}/net/dev").read_text().splitlines()[2:]
        names = {line.split(":")[0].strip() for line in lines}
        need(names == {"lo"}, f"process {pid} sees the network: {names}")


def check_home(setup, driver):
    home = os.path.realpath(os.path.expanduser("~"))
    # Folders that are shown on purpose, which may lie below the home folder.
    shown = [*setup.args.ro, *setup.args.path, str(DRIVERS / "web")]
    shown += [os.path.join(os.environ["CHESSGOLF_TOOLS"], n) for n in setup.settings.get("tool", [])]
    shown += [os.environ.get(n) for n in ("CHESSGOLF_PLAYWRIGHT", "PLAYWRIGHT_BROWSERS_PATH")]
    shown = [os.path.realpath(folder) for folder in shown if folder]

    def walk(root, path):
        try:
            names = os.listdir(root + path)
        except FileNotFoundError:
            return
        for name in names:
            child = f"{path}/{name}"
            if any(child == f or child.startswith(f + "/") for f in shown):
                continue
            need(any(f.startswith(child + "/") for f in shown), f"visible inside: {child}")
            walk(root, child)

    for pid in inside(setup, driver):
        walk(f"/proc/{pid}/root", home)


def check_limits(setup, driver):
    web = setup.get("connection") == "web"
    memory = int(setup.get("memory", "0" if web else "1024"))
    number = setup.get("processes", "512" if web else "64")
    want = {
        "Max address space": str(memory << 20) if memory else "unlimited",
        "Max processes": number,
    }
    engine = []
    for pid in inside(setup, driver):
        if Path(f"/proc/{pid}/comm").read_text().strip() not in ("bwrap", "timeout"):
            engine.append(pid)
    need(engine, "no engine process to look at")
    for pid in engine:
        text = Path(f"/proc/{pid}/limits").read_text()
        for name, value in want.items():
            line = next(l for l in text.splitlines() if l.startswith(name))
            found = line[len(name):].split()[0]
            # A program may lower a limit for itself, never raise it.
            low = value == "unlimited" or (found.isdigit() and int(found) <= int(value))
            need(low, f"{name} of process {pid} is {found}, not {value}")


def run_checks(setup, args):
    web_moves = "" if setup.get("color") == "white" else "e2e4"
    moves = web_moves if args.moves is None else args.moves
    reply = args.reply or ("e7e5" if moves else "e2e4")
    started = []
    results = []
    slowest = [1.0]

    def open_driver(how="ok", extra=()):
        driver = Driver(setup, how if setup.stand_in else "ok", extra)
        started.append(driver)
        return driver

    def ready(how="ok", extra=()):
        driver = open_driver(how, extra)
        before = time.monotonic()
        driver.start()
        slowest[0] = max(slowest[0], time.monotonic() - before)
        return driver

    def right(driver):
        line = driver.turn()
        if setup.stand_in:
            need(line == f"bestmove {reply}", f"expected 'bestmove {reply}': {driver.seen[-10:]}")
        else:
            words = line.split()
            need(words[0] == "bestmove" and words[1:] not in ([], ["(none)"]), line)

    def a_right_move():
        driver = ready()
        driver.ask(moves)
        right(driver)
        driver.quit()

    def a_wrong_move():
        driver = ready("illegal")
        driver.ask(moves)
        line = driver.turn()
        need(line == f"bestmove {args.wrong}", f"expected 'bestmove {args.wrong}': {line}")
        driver.quit()

    def a_wrong_result():
        driver = ready("wrong-ruling")
        driver.ask(moves)
        right(driver)
        rulings = [l for l in driver.seen if l.startswith("info string ruling ")]
        need(rulings, "the result did not arrive as a ruling")
        driver.quit()

    def silence():
        driver = ready("silence")
        driver.ask(moves)
        line = driver.find(ENDS, args.wait)
        need(line in (None, "bestmove"), f"silence became: {line}")
        need(not any(l.startswith("info string ruling ") for l in driver.seen), "a ruling")
        if line is None:
            driver.send("stop")
            need(driver.turn() == "bestmove", driver.seen[-1])
        driver.quit()

    def a_crash():
        driver = ready("crash")
        driver.ask(moves)
        line = driver.turn()
        need(line.startswith("info string fault "), line)
        driver.quit()

    def endless_output():
        driver = ready("flood")
        driver.ask(moves)
        need(driver.find((DROPPED,), args.patience), "the output was not cut off")
        line = driver.find(ENDS, 2)
        need(line is None, f"the flood ended the turn: {line}")
        driver.send("stop")
        need(driver.turn() == "bestmove", driver.seen[-1])
        driver.quit()

    def two_copies():
        folder = setup.prepare("ok")[1]
        before = snapshot(folder)
        first, second = ready(), ready()
        first.ask(moves)
        second.ask(moves)
        right(first)
        first.quit()
        right(second)
        inside(setup, second)
        second.send("isready")
        second.expect("readyok")
        second.quit()
        need(snapshot(folder) == before, "the run folder was changed")

    def looked_at(check):
        def run():
            driver = ready()
            check(setup, driver)
            # Again after a turn, which may have started other programs.
            driver.ask(moves)
            right(driver)
            check(setup, driver)
            driver.quit()

        return run

    def the_time_limit():
        seconds = int(2 * slowest[0]) + 4
        driver = ready(extra=("--timeout", str(seconds)))
        running = {(p, s) for p, s in driver.note().items()}
        need(running, "nothing was running")
        need(gone(running, seconds + 5), f"still running after {seconds} s: {alive(running)}")
        driver.quit()

    def the_memory_limit():
        driver = open_driver(extra=("--memory", "1"))
        for line in ("uci", "isready", "ucinewgame"):
            driver.send(line)
        driver.ask(moves)
        line = driver.find(("bestmove", "info string fault", "info string limit"), args.patience)
        need(line and not line.startswith("bestmove "), f"it ran in 1 MB: {line}")
        driver.note()
        driver.quit()

    checks = [("a right move", a_right_move)]
    if setup.stand_in:
        checks += [
            ("a wrong move", a_wrong_move),
            ("a wrong result", a_wrong_result),
            ("silence", silence),
            ("a crash", a_crash),
            ("endless output", endless_output),
        ]
    checks += [
        ("two copies at once", two_copies),
        ("no network", looked_at(check_network)),
        ("no home folder", looked_at(check_home)),
        ("the limits of the engine file", looked_at(check_limits)),
        ("the time limit stops it", the_time_limit),
        ("the memory limit stops it", the_memory_limit),
    ]
    for name, check in checks:
        try:
            check()
            results.append(True)
            print(f"ok    {name}", flush=True)
        except (Failed, OSError) as error:
            results.append(False)
            print(f"FAIL  {name}: {error}", flush=True)
        finally:
            for driver in started:
                driver.close()
            started.clear()
    if not setup.stand_in:
        print("skip  wrong move, wrong result, silence, crash, endless output: not a stand-in")
    print(f"{sum(results)} of {len(results)} checks passed; nothing may be left running after each")
    return all(results)


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("driver", type=lambda p: os.path.abspath(p))
    parser.add_argument("engine", type=Path)
    parser.add_argument("--dir", type=Path, help="the run folder of a real engine")
    parser.add_argument("--ro", action="append", default=[])
    parser.add_argument("--path", action="append", default=[])
    parser.add_argument("--setenv", action="append", default=[])
    parser.add_argument("--moves", help="the moves before the asked one (e2e4)")
    parser.add_argument("--fen", help="the position after --moves, for `needs = fen`")
    parser.add_argument("--reply", help="the stand-in's right move (e7e5)")
    parser.add_argument("--wrong", default="a1a8", help="the stand-in's wrong move")
    parser.add_argument("--wait", type=float, default=3, help="seconds that silence lasts")
    parser.add_argument("--patience", type=float, default=30, help="seconds for an answer")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="chessgolf-check-") as work:
        try:
            setup = Setup(args, Path(work))
            if not setup.stand_in and not args.dir:
                sys.exit("a real engine needs --dir, its run folder")
            passed = run_checks(setup, args)
        except Exception as error:
            sys.exit(f"cannot check: {error}")
    sys.exit(0 if passed else 1)


if __name__ == "__main__":
    main()
