#!/usr/bin/env python3
"""WHAT TO CONVERT NEXT, from a run of qa/upstream-qa.sh made with
FC_SRV_TRACE=1: for each test, the FIRST statement fcwire refused - the
one that decided the test, where the refusals after it are mostly its
consequences (a table that was never made is `Table unknown` ever
after) - grouped by its first words and counted.

Within a slice the tests run one after another, each in a directory of
its own (`pytest-<n>`), so a slice's server log splits by the path of
the attach before each refusal.

    qa/upstream-refusals.py [run directory] [how many]
"""
import collections, glob, os, re, sys

run = sys.argv[1] if len(sys.argv) > 1 else '/tmp/fbhandson/qa/out'
top = int(sys.argv[2]) if len(sys.argv) > 2 else 60
first = {}
for fn in sorted(glob.glob(os.path.join(run, 'fcwire-*.log'))):
    cur = None
    with open(fn, errors='replace') as f:
        for line in f:
            if 'op_attach' in line:
                m = re.search(r'pytest-(\d+)/', line)
                if m:
                    cur = (fn, m.group(1))
                continue
            if cur and cur not in first and ('refused' in line or 'outside the surface' in line or 'PARSE failed' in line):
                first[cur] = line.strip()
shapes = collections.Counter()
for line in first.values():
    line = re.sub(r'\\n|\\t', ' ', line)
    line = re.sub(r' +', ' ', line)
    m = re.match(r'\[(?:srv|psql)\] ([^:("]*)[:(] ?"?(.*)', line)
    kind, rest = (m.group(1).strip(), m.group(2)) if m else ('?', line)
    words = re.sub(r'[0-9]+', 'N', ' '.join(rest.lower().split()[:4]))
    shapes[(kind, words)] += 1
print(f'{len(first)} tests met a refusal; their first, by shape:')
for (kind, words), n in shapes.most_common(top):
    print(f'{n:5}  {kind} | {words}')
