#!/usr/bin/env python3
"""Adds newly made tests to official results that exist already.

usage: add_tests.py <test file with only the new tests> <folder of the new runs> <results folder>

The new tests were run with `marker test`, which writes <new runs>/<engine>/tests.json and records/.
Every scorecard gets them behind the tests of the same file, and the packed records get their records.
An engine that cannot be set up, or that plays one color, gets the same entry as in its other tests.
The placement is not recalculated: this prints every engine that failed a new test, to be looked at."""
import io
import json
import os
import sys
import tarfile

source, runs, results = sys.argv[1:4]
TIER = os.path.basename(source).split("-")[0].title()
tests = [dict(line.split(" ", 1) for line in block.strip().split("\n") if " " in line)
         for block in open(source).read().split("\n\n") if block.strip()]
added, failed = 0, []
for name in sorted(os.listdir(results)):
    path = f"{results}/{name}/{name}.json"
    if not os.path.exists(path):
        continue
    card = json.load(open(path))
    known = {t["id"] for t in card["tests"]}
    if tests[0]["test"] in known:
        continue
    run, new, records = f"{runs}/{name}", [], {}
    if os.path.exists(f"{run}/tests.json"):
        new = json.load(open(f"{run}/tests.json"))
        assert [t["id"] for t in new] == [t["test"] for t in tests], name
        assert all(t["verdict"] != "not run" for t in new), f"{name}: a new test did not run"
        for t in new:
            file = f"{run}/{t['record']}"
            records[t["record"]] = open(file, "rb").read(), int(os.path.getmtime(file))
    else:
        colors = {}
        for t in card["tests"]:
            color = next((c for c in ("white", "black") if t["id"].endswith("-" + c)), None)
            if color and t["verdict"] in ("not testable", "not applicable") and t["kind"] == "plays-on":
                colors[color] = t
        assert len(colors) == 2, f"{name}: no new run, and it was set up before"
        for t in tests:
            like = colors["white" if "-white-" in t["test"] else "black"]
            new.append({"id": t["test"], "tier": TIER, "condition": t["condition"], "kind": t["kind"],
                        "verdict": like["verdict"], "why": like["why"], "answer": "", "record": f"records/{t['test']}.txt"})
            records[new[-1]["record"]] = f"--- {like['why']} ---\n".encode(), int(os.path.getmtime(path))
    last = max(i for i, t in enumerate(card["tests"]) if t["tier"] == TIER)
    card["tests"][last + 1:last + 1] = new
    bad = [t for t in new if t["verdict"] == "failed"]
    for x in bad:  # listed as the marker lists them
        kind = next((k for k in ("illegal", "impossible") if x["why"].startswith(k)), "stopped")
        card["tier"]["mistakes"].append({"where": x["id"], "move": x["answer"].split()[0] if kind == "illegal" else "",
                                         "kind": kind, "why": (x["answer"] or "it gave no move") if kind == "stopped" else x["why"]})
    if bad:
        failed.append((name, card["tier"]["placed"], [(t["id"], t["why"], t["answer"]) for t in bad]))
    pack = f"{results}/{name}/records.tar.xz"
    with tarfile.open(pack) as old:
        files = {m.name: (old.extractfile(m).read(), m.mtime) for m in old if m.isfile()}
    files.update(records)
    with tarfile.open(pack + ".new", "w:xz", format=tarfile.GNU_FORMAT) as out:
        for item in sorted(files):
            info = tarfile.TarInfo(item)
            data, info.mtime = files[item]  # the site reads the day of the test from here
            info.size = len(data)
            out.addfile(info, io.BytesIO(data))
    os.replace(pack + ".new", pack)
    with open(path + ".new", "w") as f:
        f.write(json.dumps(card, indent=2, ensure_ascii=False) + "\n")
    os.replace(path + ".new", path)
    added += 1
print(added, "scorecards got", len(tests), "tests")
for name, placed, bad in failed:
    print(f"{name} ({placed}): {len(bad)} failed;", "; ".join(f"{i}: {w} {a}".strip() for i, w, a in bad[:30]))
