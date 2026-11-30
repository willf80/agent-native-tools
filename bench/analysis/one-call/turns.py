#!/usr/bin/env python3
"""What the calls of the gx subjects are made of: which are pure reads, and calls per family.

usage: turns.py <run_dir> [<run_dir> ...]

A call is one line of a subject's log (one wrapper invocation; commands joined with + are one call).
  look  the call holds at least one command that finds something: search, def, callers, impls, matches, outline, files
  read  the call holds only show commands (lines of files whose place the subject already had)
"""
import collections, csv, pathlib, re, sys

FIND = {"search", "def", "callers", "impls", "matches", "outline", "files"}
tot = collections.Counter()
for d in sys.argv[1:]:
    c = collections.Counter(); seqs = {}; fam = collections.defaultdict(list)
    for f in sorted(pathlib.Path(d, "gx", "logs").glob("*.tsv")):
        if f.stem == "X0": continue
        seq = ""
        for line in f.read_text().splitlines():
            p = line.split("\t", 5)
            if len(p) < 6 or p[2] == "REFUSED": continue
            words = set()
            for part in re.split(r" \+ ", p[5]):
                w = part.split()
                if w and w[0] == "gx": w = w[1:]
                words.add(w[0] if w and w[0] in FIND | {"show"} else "show")  # a first word that is a file means show
            kind = "look" if words & FIND else "read"
            c[kind] += 1; c[kind + "_bytes"] += int(p[4]); seq += kind[0]
        seqs[f.stem] = seq; fam[f.stem[0]].append(len(seq))
        c["read_after_look"] += len(re.findall(r"(?<=l)r", seq)); c["subjects"] += 1
    n = c["look"] + c["read"]
    print(f"{d.rstrip('/').split('/')[-1]}: {n} calls by {c['subjects']} subjects; look {c['look']} ({c['look_bytes']:,} bytes), read {c['read']} ({c['read_bytes']:,} bytes, {100 * c['read'] / n:.0f} % of calls); reads that follow a look directly: {c['read_after_look']}")
    print("   calls per question by family:", {k: round(sum(v) / len(v), 1) for k, v in sorted(fam.items())})
    print("   sequences:", " ".join(f"{k}:{v}" for k, v in seqs.items()))
