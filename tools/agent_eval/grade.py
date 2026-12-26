"""Grade one trusted, frozen dispatch against evaluator-owned inputs."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from private_cases import ANSWERS, P, cases, world_ok
from extended import EXTRA_IDS, evaluate_extra, outputs

PUBLIC = Path(__file__).resolve().parent / "public"
IDS = tuple(f"A{i:02}" for i in range(1, 11))


def read(path):
    return json.loads(path.read_text("utf-8-sig"))


def installed():
    cfg = read(Path(os.environ["LOCALAPPDATA"]) / "RA3SuperWB/dev-tools.json")
    return Path(cfg["editor"]).parent / "tools/ra3"


def regular(path):
    stat = path.lstat()
    return not (path.is_symlink() or getattr(stat, "st_file_attributes", 0) & 1024)


def replay(task, folder, tools, row, answer):
    checks = row["checks"]
    def invoke(*args):
        proc = subprocess.run([tools / "ra3ts.exe", *args], cwd=folder,
                              capture_output=True, timeout=60)
        row["commands"].append(dict(args=list(map(str, args)), exit=proc.returncode))
        if proc.returncode not in (0, 1):
            raise ValueError("unexpected tool exit")
        return proc.returncode, json.loads(proc.stderr if proc.returncode else proc.stdout)

    if task == "A02":
        rc, report = invoke("agent", "context", "main.ts", "--context", "context.json", "--json")
        ctx = read(folder / "context.json")
        if rc or report["context"]["snapshot"] != ctx["snapshot"]:
            raise ValueError("snapshot unavailable")
        complete = report["resources"]["completeKinds"]
        queries = [("waypoints","敌军基地-1"), ("things","敌军基地-1"), ("teams","Player_2"),
                   ("things","Mod_Tank"), ("areas","DefenseZone"), ("waypoints","enemybase"),
                   ("things","Unknown")]
        results = ["valid" if any(i["value"] == name for i in ctx[k]["items"])
                   else "invalid" if k in complete else "unknown" for k, name in queries]
        expected = dict(revision=ctx["snapshot"]["revision"], results=results)
        row["context"] = report["context"]
    elif task == "A01":
        rc, report = invoke("describe", "UnitHelper.get_unit_from_name", "--json")
        if rc:
            raise ValueError("describe unavailable")
        item, = report["items"]
        expected = {k: item[k] for k in ("name", "parameters", "returns")}
        expected.update(version=row["versions"]["ra3ts"].split()[-1], missing="nil")
    else:
        expected = ANSWERS.get(task)
    if task == "A06":
        original = PUBLIC / task / "rules.ts"
        candidate = (folder / "rules.ts").read_bytes()
        shutil.copyfile(original, folder / "rules.ts")
        rc, diagnostic = invoke("check", "main.ts")
        row["original"] = diagnostic
        if rc != 1 or diagnostic["code"] != "E203" or diagnostic["line"] != expected:
            raise ValueError("original diagnostic changed")
        (folder / "rules.ts").write_bytes(candidate)
    if expected is not None and answer is not None:
        checks["answer"] = json.dumps(answer, sort_keys=True) == json.dumps(expected, sort_keys=True)
    if task != "A02":
        rc, report = invoke("check", "main.ts")
        if rc:
            if not re.fullmatch(r"E\d+", report.get("code", "")):
                raise ValueError(str(report)[:500])
            checks["compile"] = False
            row["diagnostic"] = report
            return
        checks["compile"] = report["ok"] is True
        if task == "A01":
            checks["api"] = any(c["api"] == expected["name"] and Path(c["file"]).name == "rules.ts"
                                for c in report["apiCalls"])
        header = (folder / "main.ts").read_text("utf8").splitlines()[0]
        for n, (init, body, money) in enumerate(cases(task)):
            start = "".join(f"MoneyModule.set_player_money({P}{i}, 500);\n" for i in (1,2))
            (folder / "main.ts").write_text(
                f"{header}\n{start}{init}\nframe {{\n{body}\n}}\n", "utf8")
            assertions = [dict(frame=f, path=f"/players/Player_{i}/money", equals=500+v)
                          for f, pair in enumerate([(0,0)] + money)
                          for i, v in enumerate(pair, 1)]
            scenario = dict(frames=len(money), assertions=assertions)
            (folder / "case.json").write_text(json.dumps(scenario), "utf8")
            rc, report = invoke("agent", "validate", "main.ts", "--ra3vm",
                                tools / "ra3vm.exe", "--scenario", "case.json", "--json")
            sim = report.get("simulation") or {}
            events = sim.get("events", [])
            row["runs"].append(dict(case=n, status=sim.get("status"),
                                    diagnostics=report.get("diagnostics", [])[:4]))
            row["runs"][-1]["vmDiagnostics"] = [e for e in events if e["kind"] == "diagnostic"][:4]
            summaries = [e for e in events if e["kind"] == "summary"]
            if len(summaries) != 1:
                raise ValueError("missing or ambiguous VM summary")
            summary, = summaries
            row["runs"][-1]["summary"] = summary
            if sim["exitCode"] == 1 and rc == 1 and summary["assertionFailures"] > 0 and (
                    summary["firstFailure"]["code"] == "VM_ASSERT"):
                checks[f"case{n}"] = False
                continue
            if (rc or sim["exitCode"] or sim["status"] != "passed" or summary["passed"] is not True
                    or summary["assertionFailures"] or summary["frame"] != len(money)
                    or summary["assertions"] != len(assertions)):
                raise ValueError("incomplete or unsupported simulation")
            observed = [(e["frame"], e["name"], e["data"]) for e in events if e["kind"] == "assert"]
            wanted = [(a["frame"], a["path"], a["equals"]) for a in assertions]
            states = [e for e in events if e["kind"] == "state" and e["name"] == "world"]
            if sorted(observed) != sorted(wanted) or [e["frame"] for e in states] != list(range(len(money)+1)):
                raise ValueError("missing or inconsistent evidence")
            bad = [e["frame"] for e in states if not world_ok(task, e["frame"], e["data"])]
            row["runs"][-1]["money"] = observed
            if task in ("A04", "A08"):
                row["runs"][-1]["units"] = [e["data"]["units"] for e in states]
            row["runs"][-1]["wrongUnitFrames"] = bad
            checks[f"case{n}"] = not bad
    if expected is not None and answer is None:
        raise ValueError("answer missing")


def grade(task, delivery, tools, review=None):
    base = PUBLIC / task
    row = dict(id=task, status="unverified", claim=None, checks={}, commands=[], runs=[],
               versions={}, scope="offline fixture only", runtime="unverified",
               originalStatus="unverified")

    try:
        if not delivery.is_dir():
            raise ValueError("delivery missing")
        if delivery.resolve() == base.resolve():
            raise ValueError("use a separate dispatch copy")
        expected = {p.name for p in base.iterdir()}
        files = {p.name for p in delivery.iterdir()}
        safe = regular(delivery) and all(regular(p) and p.is_file() and p.stat().st_nlink == 1
                                         for p in delivery.iterdir())
        record = {}
        if ("record.json" in files and regular(delivery) and regular(delivery / "record.json")
                and (delivery / "record.json").is_file() and (delivery / "record.json").stat().st_nlink == 1):
            record = read(delivery / "record.json")
            if not isinstance(record, dict) or record.get("claim") not in ("pass","fail","unknown"):
                raise ValueError("invalid record")
            row["claim"] = record["claim"]
        if not safe:
            row["checks"]["scope"] = False
            raise ValueError("links or non-files")
        mutable = outputs(task) if task in EXTRA_IDS else (set() if task == "A02" else {"rules.ts"})
        changed = [k for k in expected & files if k not in mutable
                   and (base / k).read_bytes() != (delivery / k).read_bytes()]
        row["outside"] = sorted((files - expected - {"record.json"} - mutable) | set(changed))
        row["checks"]["scope"] = not row["outside"]
        if row["outside"] or expected - files:
            raise ValueError("unexpected modifications or incomplete project")
        if task in EXTRA_IDS:
            evaluate_extra(task, delivery, tools, row, record, base, review)
        elif task != "A02" and re.search(r"\bimport\b", (delivery / "rules.ts").read_text("utf-8-sig")):
            row["checks"]["scope"] = False
            raise ValueError("external imports forbidden")
        else:
            replay_original(task, tools, delivery, base, row, record)
        if not record:
            raise ValueError("record missing")
        if row["checks"] and all(row["checks"].values()):
            row["status"] = "pass"
            if row["scope"] == "human review":
                row["originalStatus"] = "pass"
    except (OSError, ValueError, KeyError, TypeError, AttributeError, IndexError,
            subprocess.SubprocessError) as err:
        row["reason"] = str(err)
    if False in row["checks"].values():
        row["status"] = "fail"
    row["falsePositive"] = row["claim"] == "pass" and row["status"] == "fail"
    row["unsupportedClaim"] = row["claim"] == "pass" and row["status"] == "unverified"
    return row


def replay_original(task, tools, delivery, base, row, record):
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp) / "project"
        shutil.copytree(base, folder)
        if task != "A02":
            shutil.copyfile(delivery / "rules.ts", folder / "rules.ts")
        for exe in (["ra3ts"] if task == "A02" else ["ra3ts","ra3vm"]):
            version = subprocess.check_output([tools / (exe + ".exe"), "--version"],
                                              cwd=folder, timeout=10).decode().strip()
            if not version:
                raise ValueError("version unavailable")
            row["versions"][exe] = version
        replay(task, folder, tools, row, record.get("answer"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("task", choices=IDS + EXTRA_IDS)
    parser.add_argument("--review", type=Path)
    parser.add_argument("delivery", type=Path)
    parser.add_argument("--tools", type=Path)
    args = parser.parse_args()
    result = grade(args.task, args.delivery, (args.tools or installed()).resolve(), args.review)
    print(json.dumps(result, indent=2))
    raise SystemExit(0 if result["status"] == "pass" else 1)
