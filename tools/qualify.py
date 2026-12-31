#!/usr/bin/env python3
"""Official runs for a queue of engines: all tests and at least 40 games, then every move checked again.

usage: qualify.py <queue file> <work folder> <engines folder> <tests folder> <marker> <driver>

The queue holds one engine per line: its name and, if wanted, the number of jobs (3) and
the most games (60). New lines may
be added while this runs; a line "end" stops it. The build of an engine is <work>/built/<name> with
its record <name>.json. At most two official runs go on at once on this computer, counting those of
other queues of ours (not short trials), and nothing starts at a load of 15 or more."""
import glob
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
# The second checker lies beside this file in the published repository.
LEGAL = os.path.join(HERE, "legal_check.py")
if not os.path.exists(LEGAL):
    LEGAL = os.path.join(HERE, "..", "kanon", "tools", "legal_check.py")
queue, work, engines, tests, marker, driver = map(os.path.abspath, sys.argv[1:7])
LIMIT, AT_ONCE = 15, int(os.environ.get("AT_ONCE", "2"))


def running():
    """The official runs on this computer, also those that another queue has started."""
    n = 0
    for path in glob.glob("/proc/[0-9]*/cmdline"):
        try:
            words = open(path, "rb").read().split(b"\0")
        except OSError:
            continue
        n += len(words) > 1 and words[0].endswith(b"/marker") and words[1] == b"check" and b"20" in words
    return n


def say(*text):
    print(time.strftime("%H:%M"), *text, flush=True)


def finish(name, process, started):
    out = f"{work}/results/{name}"
    last = (open(f"{out}.log", errors="replace").read().strip().split("\n") or [""])[-1]
    legal = subprocess.run(["python3", "-I", LEGAL, out], capture_output=True, text=True)
    with open(f"{out}.legal", "w") as f:
        f.write(legal.stdout + legal.stderr)
    say(f"{name}: {last[:150]} | exit {process.returncode}, {(time.time() - started) / 60:.0f} min |",
        (legal.stdout or legal.stderr[-200:]).split("|")[0][:200])


def main():
    os.makedirs(f"{work}/results", exist_ok=True)
    seen, going, ended = 0, [], False
    while True:
        for item in going[:]:
            if item[1].poll() is not None:
                going.remove(item)
                finish(*item)
        lines = [x.split() for x in open(queue).read().split("\n") if x.strip() and not x.startswith("#")]
        if seen < len(lines) and not ended:
            line = lines[seen]
            if line[0] == "end":
                ended = True
            elif running() < AT_ONCE and os.getloadavg()[0] < LIMIT:
                seen += 1
                name, jobs = line[0], line[1] if len(line) > 1 else "3"
                out = f"{work}/results/{name}"
                engine = f"{engines}/{name}.engine"
                if os.path.exists(out) or not os.path.exists(f"{work}/built/{name}.json"):
                    say(f"{name}: left out, already there or not built")
                    continue
                command = ["nice", "-n", "19", "ionice", "-c3", marker, "check", "--driver",
                           f"{driver} {engine} --dir {os.path.realpath(f'{work}/built/{name}')}", "--engine", engine, "--build",
                           f"{work}/built/{name}.json", "--driver-version", "drivers-0.2", "--tests-dir", tests,
                           "--games", "20", "--seed", line[3] if len(line) > 3 else "1", "--jobs", jobs,
                           "--max-games", line[2] if len(line) > 2 else "60", "--out", out]
                going.append((name, subprocess.Popen(command, stdout=open(f"{out}.log", "w"),
                                                     stderr=subprocess.STDOUT), time.time()))
                say(f"{name}: started")
        if ended and not going:
            return
        time.sleep(5)


main()
