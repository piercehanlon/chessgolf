#!/usr/bin/env python3
"""Second look: starts the engine anew for every invalid result of an official run, sets the same
position up again and asks again. The marker takes no part, and the rules in tests/tools/chessrules.py
judge.

usage: second_look.py <results folder>/<engine> <engine file> <built folder> <driver> [most positions]"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True
# tests/tools is beside tools/ in the published repository, and under chess-golf/ in ours.
for places in (("..", "tests", "tools"), ("..", "..", "chess-golf", "tests", "tools")):
    sys.path.append(os.path.join(HERE, *places))
from chessrules import Position, uci  # noqa: E402

folder, engine, built, driver = sys.argv[1:5]
most = int(sys.argv[5]) if len(sys.argv) > 5 else 8
name = os.path.basename(folder.rstrip("/"))
card = json.load(open(f"{folder}/{name}.json"))


NO_SETUP = any(x.split("#")[0].replace(" ", "").strip() == "setup=no" for x in open(engine))


def ask(line, seconds=90):
    p = subprocess.Popen(["nice", "-n", "19", "timeout", str(seconds * (20 if NO_SETUP else 1) + 60), driver, engine, "--dir", built],
                         stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True,
                         errors="replace", bufsize=1)
    try:
        steps, words, told = [("uci", "uciok"), ("isready", "readyok")], line.split(), {}
        if NO_SETUP:
            # The engine cannot be given its own moves: play the game again from the start and see
            # that it makes the same moves.
            moves = words[3:]
            for n in range(1 if len(moves) % 2 else 0, len(moves), 2):
                told[len(steps) + 1] = moves[n]
                steps += [(" ".join(["position startpos moves", *moves[:n]] if n else ["position startpos"]), None), ("go movetime 28000", "bestmove")]
        steps += [(line, None), ("go movetime 28000", "bestmove")]
        for number, (text, until) in enumerate(steps):
            p.stdin.write(text + "\n")
            while until:
                out = p.stdout.readline()
                if not out:
                    return "no answer (closed)"
                if "info string fault" in out:
                    return out.strip()
                if out.startswith(until):
                    break
            if number in told and out.split()[1] not in (told[number], told[number] + "q"):
                return f"it played another game: {out.split()[1]} instead of {told[number]} at move {number // 2}"
        return repr(" ".join(out.split()[1:]) or "nothing")
    except BrokenPipeError:
        return "no answer (closed)"
    finally:
        p.kill()
        p.wait()


def judge(line, answer):
    words = line.split()
    p = Position.from_fen(" ".join(words[2:8])) if words[1] == "fen" else Position.from_fen()
    for m in words[words.index("moves") + 1:] if "moves" in words else []:
        p = p.apply(next(x for x in p.legal() if uci(x) in (m, m + "q")))
    legal = {uci(m) for m in p.legal()}
    if not legal:
        return "the game is over here"
    return "LEGAL this time" if answer.strip("'") in legal else f"not legal; {len(legal)} legal moves here"


seen = set()
found = card["tier"]["mistakes"] or [dict(m, kind="stopped", move="") for m in card["tier"]["unconfirmed"]]
if NO_SETUP:  # the shortest games first: they are played again from the start
    found.sort(key=lambda m: os.path.getsize(f"{folder}/records/{m['where']}.txt"))
for m in found:
    if len(seen) >= most:
        break
    lines = [x.split(None, 2)[2].strip() for x in open(f"{folder}/records/{m['where']}.txt", errors="replace")
             if x.split()[1:3] == [">", "position"]]
    if not lines or lines[-1] in seen:
        continue
    seen.add(lines[-1])
    answer = ask(lines[-1])
    print(f"{name} | {m['where']} | {m['kind']} {m['move'] or m['why']} | asked again: {answer} | {judge(lines[-1], answer)}", flush=True)
    print(f"    {lines[-1][:600]}", flush=True)
