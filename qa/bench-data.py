#!/usr/bin/env python3
"""qa/bench.sh's table as the status page's data.

    qa/bench.sh > b1.txt; ...;  qa/bench-data.py b1.txt [b2.txt b3.txt] > perf.json
    qa/bench-data.py --history HISTORY.JSON PERF.JSON     # append one run

Each row: the statement, ms on the engine, ms on fire-crab, the ratio
fire-crab / engine (under 1 this server is the faster one). Given several runs,
each cell is the median. A statement that FAILED here (`!`) or measured
under 0.05 ms on either side (the clock's noise, not the statement) has no
ratio and stays out of the mean - the page says so instead of drawing it.
The summary figure is the GEOMETRIC mean of the ratios: a mean of ratios
that treats 2x slower and 2x faster as the same distance from 1.
"""
import json, math, os, re, subprocess, sys, time

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


FLOOR = 0.05  # ms: under this a figure is the clock's noise, not the statement


def build(paths):
    """One table, or several runs of it: each cell is then the MEDIAN."""
    cells, order = {}, []
    for path in paths:
        for line in open(path, errors="replace"):
            m = re.match(r"(.{46}) +([\d.]+) +([\d.]+)(!?) +(\S+)\s*$", line.rstrip("\n"))
            if not m:
                continue
            label = m.group(1).strip()
            if label not in cells:
                cells[label] = {"e": [], "f": [], "failed": False}; order.append(label)
            c = cells[label]
            c["e"].append(float(m.group(2))); c["f"].append(float(m.group(3)))
            c["failed"] = c["failed"] or bool(m.group(4))
    med = lambda v: sorted(v)[len(v) // 2]
    rows = []
    for label in order:
        c = cells[label]
        e, f, failed = med(c["e"]), med(c["f"]), c["failed"]
        ok = not failed and e >= FLOOR and f >= FLOOR
        rows.append({"label": label, "engine": e, "fc": f, "failed": failed,
                     "ratio": round(f / e, 3) if ok else None})
    rs = [r["ratio"] for r in rows if r["ratio"]]
    sha = os.environ.get("GITHUB_SHA") or subprocess.run(
        ["git", "-C", HERE, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
    repo = os.environ.get("GITHUB_REPOSITORY", "mariuz/fire-crab")
    run = os.environ.get("GITHUB_RUN_ID")
    return {
        "when": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), "commit": sha,
        "ref": os.environ.get("GITHUB_REF_NAME"),
        "run_url": f"https://github.com/{repo}/actions/runs/{run}" if run else None,
        "geomean": round(math.exp(sum(math.log(r) for r in rs) / len(rs)), 3) if rs else None,
        "faster": sum(1 for r in rs if r < 1), "measured": len(rs), "runs": len(paths), "rows": rows,
    }


def history(path, perf_path):
    p = json.load(open(perf_path))
    try:
        h = json.load(open(path))
    except (OSError, ValueError):
        h = []
    point = {"when": p["when"], "commit": p["commit"][:7], "ref": p.get("ref"), "geomean": p["geomean"],
             "faster": p["faster"], "measured": p["measured"],
             "ratios": {r["label"]: r["ratio"] for r in p["rows"]}}
    h = [x for x in h if x["commit"] != point["commit"]] + [point]
    h.sort(key=lambda x: x["when"])
    json.dump(h[-300:], open(path, "w"), separators=(",", ":"))


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "--history":
        history(sys.argv[2], sys.argv[3])
    elif len(sys.argv) >= 2:
        d = build(sys.argv[1:])
        if not d["rows"]:
            sys.exit("no benchmark rows in " + " ".join(sys.argv[1:]))
        json.dump(d, sys.stdout, separators=(",", ":"))
    else:
        sys.exit(__doc__)
