"""Automated twins of the manual Kiwi TCMS cases: create them, run them, record results.

    tools/kiwi/kiwi-auto.sh sync                create or refresh the automated cases in Kiwi
    tools/kiwi/kiwi-auto.sh run ve              rerun one section
    tools/kiwi/kiwi-auto.sh run ve-07           rerun one test
    tools/kiwi/kiwi-auto.sh run batch           rerun one Kiwi run's worth (ve or batch)
    tools/kiwi/kiwi-auto.sh run all             rerun everything automated
    tools/kiwi/kiwi-auto.sh list                keys, titles, and what is manual-only

A run updates only the automated case's result in the section's Kiwi run. Manual results
are never written. A test that did not run is left as it was. Login: ~/.tcms.conf.
"""
import configparser
import os
import re
import subprocess
import sys
from pathlib import Path

from cases import SECTIONS

REPO = Path(__file__).resolve().parents[2]
SUFFIX = " (auto)"
MANUAL_TAG = "manual-only"
MANUAL_PLAN = "Manual only"
NOTE = "**No automated test for this case:** "
# Test code and tooling may differ from the build under test; the app may not.
APP_PATHS = ["apps", "crates", "extensions", "Cargo.lock",
             ":!apps/central-shell/tests", ":!apps/central-shell/Cargo.toml"]


def kiwi():
    os.environ.setdefault("SSL_CERT_FILE", os.path.expanduser("~/kiwitcms/kiwi-cert.pem"))
    from tcms_api import TCMS
    return TCMS().exec


def git(*args):
    return subprocess.check_output(["git", "-C", str(REPO), *args], text=True).strip()


def find_run(rpc, section):
    runs = rpc.TestRun.filter({"summary__startswith": section["run"]})
    if not runs:
        sys.exit(f"No Kiwi run starting \"{section['run']}\". Create the manual suite first.")
    return max(runs, key=lambda r: r["id"])


def manual_cases(rpc, section):
    """Manual cases of a section, by title."""
    run = find_run(rpc, section)
    ids = [c["id"] for c in rpc.TestRun.get_cases(run["id"])]
    cases = rpc.TestCase.filter({"pk__in": ids, "is_automated": False})
    return run, {c["summary"]: c for c in cases}


def sync(rpc):
    for name, section in SECTIONS.items():
        run, manual = manual_cases(rpc, section)
        plan = rpc.TestPlan.filter({"pk": run["plan"]})[0]
        only = rpc.TestPlan.filter({"name": MANUAL_PLAN, "product": plan["product"]})
        only = only[0] if only else rpc.TestPlan.create({
            "product": plan["product"], "product_version": plan["product_version"],
            "name": MANUAL_PLAN, "type": plan["type"],
            "text": "Every case with no automated test. Use \"New run\" here to run just these."})
        have = {c["id"] for c in rpc.TestRun.get_cases(run["id"])}
        for key, title in section["auto"].items():
            source = manual[title]
            summary = title + SUFFIX
            text = (f"Automated twin of TC-{source['id']} \"{title}\".\n\n"
                    f"Rerun: `tools/kiwi/kiwi-auto.sh run {key}`\n\n"
                    f"Differences from the manual case: {section['differs'].get(key, 'none')}.")
            found = rpc.TestCase.filter({"summary": summary, "category": source["category"]})
            if found:
                case = found[0]
                rpc.TestCase.update(case["id"], {"text": text})
            else:
                case = rpc.TestCase.create({
                    "summary": summary, "category": source["category"], "product": plan["product"],
                    "case_status": source["case_status"], "priority": source["priority"],
                    "is_automated": True, "text": text})
            rpc.TestPlan.add_case(run["plan"], case["id"])
            if case["id"] not in have:
                rpc.TestRun.add_case(run["id"], case["id"])
        for title, reason in section["manual_only"].items():
            case = manual[title]
            rpc.TestCase.add_tag(case["id"], MANUAL_TAG)
            rpc.TestPlan.add_case(only["id"], case["id"])
            body = (case.get("text") or "").split("\n\n" + NOTE)[0]
            rpc.TestCase.update(case["id"], {"text": f"{body}\n\n{NOTE}{reason}\n"})
        unlisted = set(manual) - set(section["auto"].values()) - set(section["manual_only"])
        if unlisted:
            print(f"{name}: no decision yet for {sorted(unlisted)}")
        print(f"{name}: run {run['id']}, {len(section['auto'])} automated, "
              f"{len(section['manual_only'])} manual-only (plan {only['id']})")


def select(words):
    keys = []
    for word in words:
        hits = [k for name, s in SECTIONS.items() for k in s["auto"]
                if word in ("all", name) or k == word or k.startswith(word + "-")]
        if not hits:
            sys.exit(f"Nothing automated matches \"{word}\". See: kiwi-auto.sh list")
        keys += [k for k in hits if k not in keys]
    return keys


def execute(keys):
    env = dict(os.environ, CARGO_BUILD_JOBS="2")
    # One at a time in one process list; exact keys so ve-1 never picks up ve-10.
    proc = subprocess.run(
        ["cargo", "test", "-p", "central-shell", "--test", "kiwi", "--locked", "--", *keys],
        cwd=REPO, env=env, capture_output=True, text=True)
    results = {}
    for line in proc.stdout.splitlines():
        m = re.match(r"KIWI (\S+) (PASS|FAIL)\s*(.*)", line)
        if m:
            results[m[1]] = (m[2], m[3])
    if not results:
        print(proc.stderr[-3000:])
        sys.exit("Nothing ran (build failure?). No result was changed.")
    return results


def run(rpc, words, record=True):
    keys = select(words)
    stale = []
    for section in SECTIONS.values():
        if any(k in section["auto"] for k in keys):
            build = find_run(rpc, section)["summary"].rsplit(" ", 1)[-1]
            if subprocess.run(["git", "-C", str(REPO), "diff", "--quiet", build, "--",
                               *APP_PATHS]).returncode:
                stale.append(build)
    if stale and record:
        sys.exit(f"The app code here differs from build {stale[0]}, which the Kiwi run records. "
                 "Nothing run. Check that build out, or use --no-record to only see results.")
    results = execute(keys)
    status = {s["name"]: s["id"] for s in rpc.TestExecutionStatus.filter({})}
    commit = git("rev-parse", "--short", "HEAD")
    for name, section in SECTIONS.items():
        mine = [k for k in keys if k in section["auto"]]
        if not mine:
            continue
        run_ = find_run(rpc, section)
        for key in mine:
            if key not in results:
                print(f"{key}  did not run, result unchanged")
                continue
            verdict, why = results[key]
            print(f"{key}  {verdict}  {section['auto'][key]}" + (f"\n      {why}" if why else ""))
            if not record:
                continue
            cases = rpc.TestCase.filter({"summary": section["auto"][key] + SUFFIX})
            rows = rpc.TestExecution.filter({"run": run_["id"], "case": cases[0]["id"]}) if cases else []
            if not rows:
                print("      not in Kiwi yet; run: kiwi-auto.sh sync")
                continue
            wanted = "PASSED" if verdict == "PASS" else "FAILED"
            rpc.TestExecution.update(rows[0]["id"], {"status": status[wanted]})
            rpc.TestExecution.add_comment(rows[0]["id"], f"{wanted} at {commit}. {why}".strip())
    failed = sum(v == "FAIL" for v, _ in results.values())
    print(f"{len(results) - failed} passed, {failed} failed")
    return 1 if failed else 0


def main():
    args = sys.argv[1:]
    record = "--no-record" not in args
    args = [a for a in args if a != "--no-record"]
    if args[:1] == ["list"]:
        for section in SECTIONS.values():
            for key, title in section["auto"].items():
                print(f"{key}  {title}")
            for title, reason in section["manual_only"].items():
                print(f"manual only: {title}: {reason}")
        return 0
    if args[:1] == ["sync"]:
        sync(kiwi())
        return 0
    if args[:1] == ["run"] and len(args) > 1:
        return run(kiwi(), args[1:], record)
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main())
