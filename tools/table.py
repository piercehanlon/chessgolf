#!/usr/bin/env python3
"""Prints one table of the official results: usage: table.py [--json <file>] <claims file> <results folder>...
With --json, the same facts also go into that file, for the site and the public folder.
The claims file is made from the list of the site; descriptions.txt beside this file
holds the texts and the few placements that we corrected by hand."""
import glob
import json
import os
import re
import sys
from collections import Counter

TIERS = "Par", "Birdie", "Eagle", "Albatross"
args = sys.argv[1:]
out = args[1] if args[0] == "--json" else None
args = args[2:] if out else args
claims = json.load(open(args[0]))
texts = {}
for block in re.split(r"^## ", open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "descriptions.txt")).read(), flags=re.M)[1:]:
    name, *lines = block.strip().split("\n")
    if name in texts or any(not re.match(r"[PSCAF]: \S", line) for line in lines):
        sys.exit(f"descriptions.txt: {name} is there twice, or a line does not begin with P:, S:, C:, A: or F:")
    texts[name] = {line[0]: line[3:] for line in lines}
print("| Engine | Size counted | Claimed | Placed | Par | Birdie | Eagle | Albatross | Clean games | Invalid results | Slowest move | Notes |")
print("| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | --- | ---: | --- |")
rows, facts = [], {}
for folder in args[1:]:
    for path in glob.glob(f"{folder}/*/*.json"):
        name = os.path.basename(path)[:-5]
        if name == os.path.basename(os.path.dirname(path)):
            rows.append((json.load(open(path)), name))
for d, name in sorted(rows, key=lambda r: (r[0]["engine"]["size"] or 0, r[1])):
    t = d["tier"]
    passed, every = Counter(), Counter()
    for x in d["tests"]:
        if x["verdict"] in ("not testable", "not applicable"):
            continue
        every[x["tier"]] += 1
        passed[x["tier"]] += x["verdict"] == "passed"
    placed = {"proven": f"{t['tested']}, proven", "bogey": "Bogey", "claim": "Not placed yet"}.get(t["placed"], t["placed"])
    text = texts.pop(name, {})
    if not text.get("S"):
        sys.exit(f"descriptions.txt has no summary for {name}")
    placed, note = text.get("P", placed), text["S"]
    kinds = Counter(m["kind"] for m in t["mistakes"])
    bad = [f"{v} {k}" for k, v in kinds.items()] + ([f"{len(t['wrong_rulings'])} wrong rulings"] if t["wrong_rulings"] else [])
    claim = claims.get(name, {}).get("tier") or "-"
    slow = d["games"].get("slowest_ms") or 0
    facts[name] = {
        "placed": placed.replace(", proven", ""), "claimed": claims.get(name, {}).get("tier") or "",
        "size": d["engine"]["size"], "language": claims.get(name, {}).get("lang", ""), "reason": note,
        "checked": text.get("C", ""), "about": text.get("A", ""), "proof": text["F"].split(", ") if "F" in text else [],
        "tests": {k: [passed[k], every[k]] for k in TIERS}, "games": d["games"]["played"],
        "clean_games": d["games"]["clean"], "invalid": dict(kinds), "wrong_rulings": len(t["wrong_rulings"]), "slowest_ms": slow}
    print(f"| {name} | {d['engine']['size']:,} | {claim} | {placed} | "
          + " | ".join(f"{passed[k]}/{every[k]}" if every[k] else "-" for k in TIERS)
          + f" | {d['games']['clean']}/{d['games']['played']} | {', '.join(bad) or '-'} | {slow / 1000:.1f} s | {note} |")
if texts:
    sys.exit(f"descriptions.txt describes engines without a result: {sorted(texts)}")
if out:
    with open(out, "w") as f:
        json.dump(facts, f, indent=1, ensure_ascii=False)
        f.write("\n")
