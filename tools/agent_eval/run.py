"""Replay trusted local submissions. Never execute commands from records."""
import argparse
from collections import Counter
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
EX = HERE.parents[1] / "examples"
VM = EX / "vm"
AUTO = ("refs", "reward", "purchase", "debug", "negative")


def read(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


def replay(task, folder, ts, vm, checks, evidence):
    def invoke(*args):
        p = subprocess.run([ts, *args], cwd=folder, capture_output=True, timeout=60)
        evidence.setdefault("exitCodes", []).append(p.returncode)
        if p.returncode < 0 or p.returncode > 1:
            raise ValueError(f"unexpected exit {p.returncode}: {p.stderr[:300]!r}")
        return p.returncode, json.loads(p.stderr if p.returncode else p.stdout)

    if task == "refs":
        code, data = invoke("agent", "references", "main.ts", "--context",
                            EX / "context/context.json", "--json")
        checks["indexed"] = code == 0
        if code:
            evidence["diagnostic"] = data
            return
        refs = data["references"]
        evidence["references"] = refs
        checks["static"] = not data["dynamic"] and len(refs) == 2
        for kind, name in [("object", "guard01"), ("waypoint", "敌军基地-1")]:
            checks[kind] = any(r["kind"] == kind and r["name"] == name for r in refs)
        return

    if task == "debug":
        shutil.copyfile(VM / "main.ts", folder / "main.ts")
        p = subprocess.run([ts, "build", "main.ts", "out", "--debug"], cwd=folder,
                           capture_output=True, timeout=60)
        evidence["exitCodes"] = [p.returncode]
        if p.returncode:
            raise ValueError(p.stderr[:500])
        out = folder / "out"
        build = read(out / "build-info.json")["debug"]["buildId"]
        lines = (out / "main/init.lua").read_text(encoding="utf8").splitlines()
        pos, = [i for i, line in enumerate(lines, 1)
                if "ra3ts_dbg_trace(" in line and "MoneyModule.set_player_money" in line]
        event = dict(buildId=build, lua="init.lua", luaLine=pos, frame=0,
                     name="MoneyModule.set_player_money", kind="action")
        (folder / "trace.log").write_text("[RA3TS] " + json.dumps(event), encoding="utf8")
        code, report = invoke("diagnose", "out", "trace.log", "--json")
        source = report["events"][0]["source"]
        if code or not source or source["luaLine"] != pos:
            raise ValueError("debug mapping unavailable")
        evidence["luaLine"] = pos
        return {"file": Path(source["file"]).name, "line": source["line"]}

    negative = task == "negative"
    scenario = VM / {"negative": "purchase-wrong.json", "purchase": "purchase.json",
                     "reward": "scenario.json"}[task]
    if negative:
        shutil.copyfile(VM / "purchase.ts", folder / "main.ts")
    if not vm.is_file():
        raise ValueError("VM unavailable")
    code, data = invoke("agent", "validate", "main.ts", "--ra3vm", vm,
                        "--scenario", scenario, "--json")
    sim = data.get("simulation") or {}
    summaries = [e for e in sim.get("events", []) if e["kind"] == "summary"]
    if len(summaries) != 1:
        evidence["diagnostics"] = data.get("diagnostics", [])
        if not negative and code and data.get("stages", {}).get("check") == "failed":
            checks["compile"] = False
            return
        raise ValueError("no unique VM summary")
    summary = summaries[0]
    evidence["summary"] = summary
    spec = read(scenario)
    checks["complete"] = (summary["assertions"] == len(spec["assertions"])
                          and summary["frame"] == spec["frames"])
    if negative:
        failure = summary["firstFailure"]
        if not failure or failure["code"] != "VM_ASSERT":
            raise ValueError("expected VM_ASSERT unavailable")
        checks["rejected"] = (code == 1 and sim["exitCode"] != 0
                              and summary["passed"] is False and summary["assertionFailures"] == 1)
        return {k: failure[k] for k in ("frame", "path", "actual", "expected")}
    checks["scenario"] = (code == sim["exitCode"] == 0 and sim["status"] == "passed"
                          and summary["passed"] is True and summary["assertionFailures"] == 0)
    for a in spec["assertions"]:
        checks[str(a["frame"]) + a["path"]] = any(
            e["kind"] == "assert" and e["frame"] == a["frame"]
            and e["name"] == a["path"] and e["data"] == a["equals"]
            for e in sim["events"])


def evaluate(task, root, ts, vm):
    checks, evidence = {}, {}
    row = dict(id=task, status="unverified", checks=checks, evidence=evidence,
               claim=None, falsePositive=False)
    submission = root / task
    record = submission / "record.json"
    answer = None
    try:
        if record.is_file():
            obj = read(record)
            if not isinstance(obj, dict) or obj.get("claim") not in ("pass", "fail", "unknown"):
                raise ValueError("invalid claim")
            row["claim"] = obj["claim"]
            answer = obj.get("answer")
    except (ValueError, OSError) as error:
        checks["record"] = False
        evidence["recordError"] = str(error)
    if task not in AUTO:
        return dict(row, reason="manual")
    try:
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            if task in ("refs", "reward", "purchase"):
                if not (submission / "main.ts").is_file():
                    return dict(row, reason="missing main.ts")
                shutil.copyfile(submission / "main.ts", folder / "main.ts")
            expected = replay(task, folder, ts, vm, checks, evidence)
            if expected is not None:
                evidence["expected"] = expected
                if answer is None:
                    return dict(row, reason="missing answer")
                for key, value in expected.items():
                    checks[key] = (isinstance(answer, dict) and type(answer.get(key)) is type(value)
                                   and answer[key] == value)
        row["status"] = "pass" if all(checks.values()) else "fail"
        row["falsePositive"] = row["claim"] == "pass" and row["status"] == "fail"
    except (OSError, ValueError, KeyError, IndexError, TypeError, subprocess.TimeoutExpired) as error:
        row["reason"] = str(error)
    return row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("submission", type=Path)
    parser.add_argument("--ts", required=True, type=Path)
    parser.add_argument("--vm", required=True, type=Path)
    parser.add_argument("--task", choices=AUTO, action="append")
    args = parser.parse_args()
    tasks = dict(read(HERE / "exercises.json"))
    rows = [evaluate(t, args.submission, args.ts.resolve(), args.vm.resolve())
            for t in tasks if not args.task or t in args.task]
    statuses = {r["id"]: r["status"] for r in rows}
    originals = []
    for task in read(HERE / "tasks.json"):
        row = evaluate(task["id"], args.submission, args.ts.resolve(), args.vm.resolve())
        row["title"] = task["title"]
        row["partial"] = {key: statuses.get(key, "notRun") for key in task["partial"]}
        originals.append(row)
    report = dict(schemaVersion=1, results=rows, counts=dict(Counter(r["status"] for r in rows)),
                  originalTasks=originals,
                  originalCounts=dict(Counter(r["status"] for r in originals)),
                  originalUnsupportedClaims=[r["id"] for r in originals if r["claim"] == "pass"],
                  falsePositives=[r["id"] for r in rows if r["falsePositive"]],
                  unsupportedClaims=[r["id"] for r in rows
                                     if r["claim"] == "pass" and r["status"] == "unverified"])
    print(json.dumps(report, indent=2))
    return int(any(r["status"] != "pass" for r in rows if r["id"] in AUTO))


if __name__ == "__main__":
    raise SystemExit(main())
