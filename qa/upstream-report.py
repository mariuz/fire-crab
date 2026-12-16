#!/usr/bin/env python3
"""The upstream suite's run (qa/upstream-qa.sh -o DIR) against a baseline.

    qa/upstream-report.py DIR [--also DIR2] [--baseline qa/upstream-passing.txt]
                          [--json OUT.json] [--passing OUT.txt] [--regressed OUT.txt]

The suite cannot be red for the tests fire-crab does not pass yet - most
of them. What a run is held to is the BASELINE: the ids that are known
to pass. A baseline id that no longer passes is a REGRESSION (exit 1);
an id that passes and is not in the baseline is NEWS to commit.

--also DIR2  a second run of some of the files (the regressed ones, run
             again): a test passes if it passed in either, because the
             suite's failures under a parallel run are not all steady.
--regressed  the test FILES holding a regression, one per line, as paths
             qa/upstream-qa.sh takes.
Prints a Markdown summary (the job summary of the workflow).
"""
import argparse, collections, glob, json, os, re, subprocess, sys, time
import xml.etree.ElementTree as ET

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def read(out, side):
    res = {}
    for d in glob.glob(f"{out}/{side}-*.dead"):
        for line in open(d):
            _, _, path = line.strip().partition(" ")
            res[path[:-3].replace("/", ".") + "::(file)"] = "error"
    for f in glob.glob(f"{out}/{side}-*/*.xml"):
        try:
            root = ET.parse(f).getroot()
        except ET.ParseError:
            continue
        for tc in root.iter("testcase"):
            tid = tc.get("classname", "") + "::" + tc.get("name", "")
            kind = "passed"
            for child in tc:
                if child.tag in ("failure", "error", "skipped"):
                    kind = {"failure": "failed", "error": "error", "skipped": "skipped"}[child.tag]
                    break
            res[tid] = kind
    return res


def group(tid):
    parts = tid.split("::")[0].split(".")
    if len(parts) > 2 and parts[1] == "functional":
        return ".".join(parts[1:3])
    return parts[1] if len(parts) > 1 else tid


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("dir"); ap.add_argument("--also")
    ap.add_argument("--baseline", default=os.path.join(HERE, "qa/upstream-passing.txt"))
    ap.add_argument("--json"); ap.add_argument("--passing"); ap.add_argument("--regressed")
    a = ap.parse_args()
    fc = read(a.dir, "fc")
    if a.also:
        for tid, kind in read(a.also, "fc").items():
            if kind == "passed" or tid not in fc:
                fc[tid] = kind
    eng = read(a.dir, "engine")
    passing = sorted(t for t, k in fc.items() if k == "passed")
    try:
        base = [l.strip() for l in open(a.baseline) if l.strip() and not l.startswith("#")]
    except OSError:
        base = []
    pset = set(passing)
    regress = sorted(t for t in base if t not in pset)
    news = sorted(pset - set(base))
    tab = collections.defaultdict(collections.Counter)
    for tid, kind in fc.items():
        tab[group(tid)][kind] += 1
    ran = sum(1 for k in fc.values() if k != "skipped")
    if a.passing:
        with open(a.passing, "w") as f:
            f.write("\n".join(passing) + "\n")
    if a.regressed:
        files = sorted({t.split("::")[0].replace(".", "/") + ".py" for t in regress})
        with open(a.regressed, "w") as f:
            f.write("".join(x + "\n" for x in files))
    died = []
    for d in filter(None, [a.dir, a.also]):
        p = os.path.join(d, "server-died.txt")
        if os.path.exists(p):
            died += [l.strip() for l in open(p) if l.strip()]
    if a.json:
        prev = {}
        try:
            prev = json.load(open(os.path.join(HERE, "site/data/upstream.json")))
        except (OSError, ValueError):
            pass
        engine = prev.get("engine")
        if eng:
            engine = {"passed": sum(1 for k in eng.values() if k == "passed"),
                      "total": sum(1 for k in eng.values() if k != "skipped"),
                      "measured": time.strftime("%Y-%m-%d", time.gmtime())}
        repo = os.environ.get("GITHUB_REPOSITORY", "mariuz/fire-crab")
        run = os.environ.get("GITHUB_RUN_ID")
        sha = os.environ.get("GITHUB_SHA") or subprocess.run(
            ["git", "-C", HERE, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
        json.dump({
            "measured": time.strftime("%Y-%m-%d", time.gmtime()),
            "suite": "FirebirdSQL/firebird-qa",
            "commit": sha,
            "run_url": f"https://github.com/{repo}/actions/runs/{run}" if run else None,
            "fire_crab": {"passed": len(passing), "total": ran},
            "engine": engine,
            "baseline": len(base), "regressions": regress[:200], "news": len(news),
            "server_died": len(died),
            "groups": [{"name": g, "passed": c["passed"], "failed": c["failed"], "error": c["error"],
                        "skipped": c["skipped"]} for g, c in sorted(tab.items())],
        }, open(a.json, "w"), separators=(",", ":"))
    pct = 100.0 * len(passing) / ran if ran else 0
    print(f"## The upstream suite: {len(passing)} of {ran} pass ({pct:.1f}%)\n")
    print(f"Baseline {len(base)} ids · **{len(regress)} regression(s)** · {len(news)} newly passing · fcwire died {len(died)} time(s)\n")
    if regress:
        print("### Regressions (in the baseline, not passing now)\n")
        for t in regress[:100]:
            print(f"- `{t}` ({fc.get(t, 'did not run')})")
        print()
    print("| group | pass | fail | error | skip |\n|---|---:|---:|---:|---:|")
    for g, c in sorted(tab.items()):
        print(f"| {g} | {c['passed']} | {c['failed']} | {c['error']} | {c['skipped']} |")
    if news:
        print(f"\n<details><summary>{len(news)} newly passing (commit the artifact's upstream-passing.txt to keep them)</summary>\n")
        for t in news[:400]:
            print(f"- `{t}`")
        print("\n</details>")
    return 1 if regress else 0


if __name__ == "__main__":
    sys.exit(main())
