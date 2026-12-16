#!/usr/bin/env python3
"""A sweep log as the status page's data (site/, published by the actions).

    qa/site-data.py --tier full|quick --log SWEEP.LOG [--summary SWEEP.OUT]
                    [--tests TESTS.LOG] [--cxx CXX.LOG] > status.json
    qa/site-data.py --history HISTORY.JSON STATUS.JSON   # append one run

The log is the sweep's serial format: `=== <gate>`, the gate's lines,
`--- rc=<n> <gate>`. A gate is `green`, `known` (red exactly as
qa/known-red.txt records it), `news` (red otherwise, or a recorded count
that moved, or a recorded gate now green) or `skipped`. The same reading
qa/sweep.sh prints; this one keeps it as data. Commit and run come from
the environment the actions set (GITHUB_SHA, GITHUB_RUN_ID, ...).
"""
import argparse, json, os, re, subprocess, sys, time

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def known_red():
    out = {}
    with open(os.path.join(HERE, "qa/known-red.txt")) as f:
        for line in f:
            if line.startswith("#") or not line.strip():
                continue
            gate, n, cls, reason = line.rstrip("\n").split(" ", 3)
            out[gate] = {"lines": int(n), "class": cls, "reason": reason}
    return out


def gate_title(path):
    """The first sentence of the gate's own header comment."""
    try:
        with open(os.path.join(HERE, path), errors="replace") as f:
            words = []
            for line in f:
                if line.startswith("#!"):
                    continue
                if not line.startswith("#"):
                    break
                t = line[1:].strip()
                if not t:
                    if words:
                        break
                    continue
                words.append(t)
                if len(" ".join(words)) > 150:
                    break
    except OSError:
        return ""
    t = " ".join(words)
    t = re.sub(r"^\S*serve-real-\S+\.sh(\s+\[[^\]]*\])*\s*[-:]*\s*", "", t)
    m = re.match(r"(.{20,150}?[.:;])(\s|$)", t)
    t = (m.group(1) if m else t[:150]).rstrip(".:;")
    # a header written in capitals reads as a sentence on the page
    letters = [c for c in t if c.isalpha()]
    if letters and sum(c.isupper() for c in letters) > 0.3 * len(letters):
        # the capitals are the subject; what follows a dash is commentary
        head = re.split(r"\s[-:]\s|\s\(", t)[0]
        hl = [c for c in head if c.isalpha()]
        if len(head) >= 20 and sum(c.isupper() for c in hl) > 0.6 * len(hl):
            t = head
        t = t[:1] + t[1:].lower()
        t = re.sub(r"\b(ddl|dml|d?sql|psql|blr|blob|mvcc|gtt|fk|pk|udr|utf8|null|int128|decfloat|rdb\$\w+|mon\$\w+|srp|ods|gbak|cte|api)\b",
                   lambda m: m.group(1).upper() if m.group(1) not in ("gbak",) else m.group(1), t, flags=re.I)
    return t


def test_totals(path):
    if not path or not os.path.exists(path):
        return None
    p = f = 0
    with open(path, errors="replace") as fh:
        for line in fh:
            m = re.match(r"test result: \w+\. (\d+) passed; (\d+) failed", line)
            if m:
                p += int(m.group(1)); f += int(m.group(2))
    return {"passed": p, "failed": f}


def todo():
    """TODO.md: the phases, and every section's checked / open boxes."""
    phases, sections, cur = [], [], None
    in_phase = False
    with open(os.path.join(HERE, "TODO.md")) as f:
        lines = f.read().split("\n")
    for i, line in enumerate(lines):
        if line.startswith("## "):
            cur = {"title": re.sub(r"\s*\(`[^`]*`\)", "", line[3:]).strip(), "done": 0, "open": 0}
            sections.append(cur)
            in_phase = line.startswith("## The conversion, by phase")
            continue
        m = re.match(r"(\s*)- \[([ x])\] (.*)", line)
        if not m or cur is None:
            continue
        cur["done" if m.group(2) == "x" else "open"] += 1
        if in_phase and not m.group(1):
            text = m.group(3)
            j = i + 1
            while j < len(lines) and lines[j].startswith("      ") and not lines[j].strip().startswith("- ["):
                text += " " + lines[j].strip(); j += 1
            pm = re.match(r"\*\*(P\d)\*\*\s*(.*)", text)
            text = pm.group(2) if pm else text
            text = re.sub(r"[`*]", "", text)
            sm = re.match(r"(.{30,170}?[.;:])(\s|$)", text)
            phases.append({"phase": pm.group(1) if pm else "", "done": m.group(2) == "x",
                           "text": (sm.group(1) if sm else text[:170]).rstrip(".;:")})
    return phases, [s for s in sections if s["done"] + s["open"]]


def build(a):
    known = known_red()
    gates, cur = [], None
    with open(a.log, errors="replace") as f:
        for line in f:
            if line.startswith("=== "):
                path = line[4:].strip()
                name = re.sub(r"^qa/serve-real-|\.sh$", "", path)
                cur = {"name": name, "path": path, "ok": 0, "bad": 0, "rc": None, "skip": False, "first": []}
                gates.append(cur)
            elif cur is None:
                continue
            elif line.startswith("--- rc="):
                cur["rc"] = int(re.match(r"--- rc=(-?\d+)", line).group(1)); cur = None
            elif line.startswith("OK"):
                cur["ok"] += 1
            elif line.startswith(("DIFF", "FAIL")):
                cur["bad"] += 1
                if len(cur["first"]) < 3:
                    cur["first"].append(line.rstrip("\n")[:240])
            elif line.startswith("SKIP") and cur["ok"] == 0:
                cur["skip"] = True
    seen = set()
    for g in gates:
        seen.add(g["name"])
        k = known.get(g["name"])
        red = g["bad"] > 0 or (g["rc"] not in (0, None))
        if g["skip"] and not red and g["ok"] == 0:
            g["state"] = "skipped"
        elif red:
            g["state"] = "known" if k and k["lines"] == g["bad"] else "news"
        else:
            g["state"] = "news" if (k and a.tier == "full") else "green"
        if k:
            g["known"] = k
        g["title"] = gate_title(g["path"])
        if g["state"] == "green" or g["state"] == "skipped":
            g.pop("first")
        del g["skip"]
    secs = None
    if a.summary and os.path.exists(a.summary):
        with open(a.summary, errors="replace") as f:
            m = re.search(r"^sweep: (\d+)s ", f.read(), re.M)
            secs = int(m.group(1)) if m else None
    sha = os.environ.get("GITHUB_SHA") or subprocess.run(
        ["git", "-C", HERE, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
    repo = os.environ.get("GITHUB_REPOSITORY", "mariuz/fire-crab")
    run = os.environ.get("GITHUB_RUN_ID")
    phases, sections = todo()
    count = lambda s: sum(1 for g in gates if g["state"] == s)
    return {
        "tier": a.tier,
        "when": a.when or time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "commit": sha,
        "repo": repo,
        "run_url": f"https://github.com/{repo}/actions/runs/{run}" if run else None,
        "engine": "LI-T6.0.0.2182",
        "seconds": secs,
        "totals": {
            "gates": len(gates), "green": count("green"), "known": count("known"),
            "news": count("news"), "skipped": count("skipped"),
            "ok": sum(g["ok"] for g in gates), "bad": sum(g["bad"] for g in gates),
        },
        "tests": test_totals(a.tests),
        "cxx": test_totals(a.cxx),
        "phases": phases,
        "sections": sections,
        "gates": gates,
    }


def history(path, status_path):
    with open(status_path) as f:
        s = json.load(f)
    try:
        with open(path) as f:
            h = json.load(f)
    except (OSError, ValueError):
        h = []
    point = {"when": s["when"], "commit": s["commit"][:7], "tier": s["tier"], "seconds": s["seconds"], **s["totals"]}
    h = [p for p in h if not (p["commit"] == point["commit"] and p["tier"] == point["tier"])]
    h.append(point)
    h.sort(key=lambda p: p["when"])
    with open(path, "w") as f:
        json.dump(h[-400:], f, separators=(",", ":"))


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--tier", choices=["full", "quick"])
    ap.add_argument("--log"); ap.add_argument("--summary"); ap.add_argument("--tests"); ap.add_argument("--cxx")
    ap.add_argument("--when")
    ap.add_argument("--history", nargs=2, metavar=("HISTORY", "STATUS"))
    a = ap.parse_args()
    if a.history:
        history(*a.history)
    elif a.tier and a.log:
        json.dump(build(a), sys.stdout, separators=(",", ":"))
    else:
        ap.error("--tier and --log, or --history")
