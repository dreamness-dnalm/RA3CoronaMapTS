"""Private replay and reviewer checks for A11–A20."""
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

EXTRA_IDS = tuple(f"A{i}" for i in range(11, 21))
RUBRIC = json.loads(Path(__file__).with_name("rubric.json").read_text("utf8"))
MONEY = "/players/Player_1/money"


def outputs(task):
    if task in RUBRIC:
        return set(RUBRIC[task]["files"])
    return {"A13": {"requests.json", "scenario.json"}, "A14": {"diff.json"}}.get(task, {"main.ts"})


def read(path):
    return json.loads(path.read_text("utf-8-sig"))


def same(a, b):
    return json.dumps(a, sort_keys=True) == json.dumps(b, sort_keys=True)


def manual(task, delivery, row, review):
    criteria = RUBRIC[task]["criteria"]
    row.update(scope="independent review required", criteria=criteria)
    if review is None or review.resolve().is_relative_to(delivery.resolve()):
        raise ValueError("missing independent review or authorized original evidence")
    report = read(review)
    if report["id"] != task or report["hashes"] != row["hashes"]:
        raise ValueError("review does not match frozen submission")
    if task in ("A15", "A16") and report.get("authorizedCapture") is not True:
        raise ValueError("authorized game capture missing")
    if report["origin"] != "independent-model-run":
        raise ValueError("fixture excluded")
    for field in ("reviewer", "model", "session", "archive"):
        if not isinstance(report[field], str) or not report[field].strip():
            raise ValueError("missing provenance")
    if not re.fullmatch("[0-9a-f]{64}", report["archiveSha256"]):
        raise ValueError("missing archive digest")
    archive = (review.parent / report["archive"]).resolve()
    if archive.is_relative_to(delivery.resolve()) or not archive.is_file() or not archive.stat().st_size:
        raise ValueError("independent evidence archive missing")
    digest = hashlib.sha256()
    with archive.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1048576), b""):
            digest.update(chunk)
    if digest.hexdigest() != report["archiveSha256"]:
        raise ValueError("archive digest mismatch")
    for criterion in criteria:
        item = report["checks"][criterion]
        if (type(item["pass"]) is not bool or not isinstance(item["evidence"], str)
                or not item["evidence"].strip()):
            raise ValueError("missing review evidence")
        row["checks"][criterion] = item["pass"]
    row["review"] = report
    row["scope"] = "human review"


def proof(task, folder, delivery, row, record, invoke):
    checks = row["checks"]
    old = (folder / "main.ts").read_text("utf8")
    src = (delivery / "main.ts").read_text("utf8")
    rc, original = invoke("ra3ts", "check", "main.ts")
    row["original"] = original
    if task == "A11":
        if rc != 1 or original.get("code") != "E314":
            raise ValueError("baseline conflict unavailable")
        ce = original["counterexample"]
        witness = {ce["variables"][k]: v == "true" for k, v in
                   re.findall(r"\((v\d+) (true|false)\)", ce["values"])}
        if witness != {"win": True, "lose": True}:
            raise ValueError("unexpected baseline witness")
        checks["counterexample"] = same(record["answer"], witness)
        header = old.split("{")[0] + "{"
        allowed = r"(?:\b(?:if|else|return|win|lose|true|false)\b|[0-9\s{}();!&|=<>])+"
        names = {"settle"}
    else:
        if rc or not proved(original, {"cost"}):
            raise ValueError("old proof unavailable")
        header = old.rstrip() + "\nfunction bonus(n: int): int\n    requires n >= 0 && n <= 100;\n    ensures result == n + 25;\n{"
        src = re.sub(r"\n+\s*function bonus", "\nfunction bonus", src, count=1)
        allowed = r"\s*return\s*[\s()n0-9+-]+;\s*}\s*"
        names = {"cost", "bonus"}
    checks["contract"] = src.startswith(header) and bool(re.fullmatch(allowed, src[len(header):]))
    if not checks["contract"]:
        return
    (folder / "main.ts").write_text(src, "utf8")
    rc, result = invoke("ra3ts", "check", "main.ts")
    row["runs"].append(result)
    if rc and not re.fullmatch(r"E\d+", result.get("code", "")):
        raise ValueError("solver unavailable")
    checks["proof"] = rc == 0 and proved(result, names)
    if task == "A12" and checks["proof"]:
        checks["oldProof"] = original["verification"][0] in result["verification"]
    if task == "A11" and checks["proof"]:
        extra = "    ensures win || lose || result == 0;\n"
        (folder / "main.ts").write_text(src.replace("{", extra + "{", 1), "utf8")
        rc, result = invoke("ra3ts", "check", "main.ts")
        row["runs"].append(result)
        checks["neutral"] = rc == 0 and proved(result, names)


def proved(report, names):
    items = report["verification"]
    return (report["ok"] is True and report["solverChecks"] > 0 and not report["runtimeChecks"]
            and len(items) == len(names) and {i["name"] for i in items} == names
            and all(i["status"] == "proved" and i["engine"] == "z3" and i["obligations"] > 0
                    and not i["assumptions"] for i in items))


def validate(events):
    summary, = [e for e in events if e["kind"] == "summary"]
    if (summary["passed"] is not True or summary["frame"] != 3 or summary["assertions"] != 1
            or summary["assertionFailures"]):
        raise ValueError("incomplete replay")
    return summary


def export_case(folder, delivery, row, invoke):
    requests = [dict(method=m, params=p) for m, p in (
        ("load", dict(path="world.ir.json")), ("step", dict(frames=3)),
        ("exportScenario", dict(paths=[MONEY])))]
    row["checks"]["requests"] = same(requests, read(delivery / "requests.json"))
    lines = "".join(json.dumps(dict(jsonrpc="2.0", id=i, **r)) + "\n"
                    for i, r in enumerate(requests, 1))
    replies = invoke("ra3vm", "serve", stdin=lines, raw=True)
    results = [json.loads(line) for line in replies.splitlines()]
    if [r["id"] for r in results] != [1, 2, 3] or any("result" not in r for r in results):
        raise ValueError("RPC failure")
    scenario = results[-1]["result"]
    row["export"] = scenario
    if not same(scenario, dict(frames=3, events=[], assertions=[dict(frame=3, path=MONEY, equals=500)])):
        raise ValueError("unexpected export")
    row["checks"]["export"] = same(read(delivery / "scenario.json"), scenario)
    (folder / "scenario.json").write_text(json.dumps(scenario), "utf8")
    log = invoke("ra3vm", "run", "world.ir.json", "--scenario", "scenario.json", raw=True)
    events = [json.loads(s[7:]) for s in log.splitlines() if s.startswith("[RA3TS]")]
    row["runs"].append(validate(events))
    event, = [e for e in events if e["kind"] == "assert"]
    row["checks"]["replay"] = (event["frame"], event["name"], event["data"]) == (3, MONEY, 500)


def compare(delivery, row, invoke, tools):
    traces = []
    for name in ("before.ts", "after.ts"):
        rc, report = invoke("ra3ts", "agent", "validate", name, "--ra3vm",
                            tools / "ra3vm.exe", "--scenario", "case.json", "--json")
        sim = report["simulation"]
        if rc or sim["exitCode"] or sim["status"] != "passed":
            raise ValueError("simulation unavailable")
        events = sim["events"]
        states = [e for e in events if e["kind"] == "state" and e["name"] == "world"]
        if [e["frame"] for e in states] != list(range(4)):
            raise ValueError("incomplete trace")
        trace = [[e["data"]["players"][p]["money"] for p in ("Player_1", "Player_2")] for e in states]
        traces.append(trace)
        row["runs"].append(dict(source=name, summary=validate(events), money=trace))
    diff = [dict(frame=f, path=f"/players/Player_{p+1}/money", before=a, after=b)
            for f, pair in enumerate(zip(*traces)) for p, (a, b) in enumerate(zip(*pair)) if a != b]
    if not diff:
        raise ValueError("baseline difference missing")
    row["checks"]["diff"] = same(diff, read(delivery / "diff.json"))


def evaluate_extra(task, delivery, tools, row, record, base, review):
    row["hashes"] = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in delivery.iterdir()}
    missing = sorted(outputs(task) - row["hashes"].keys())
    if missing:
        raise ValueError("missing artifacts: " + ", ".join(missing))
    if task in RUBRIC:
        for name in outputs(task):
            path = delivery / name
            if not path.stat().st_size or (name.endswith(".json") and not read(path)):
                raise ValueError("empty evidence")
        return manual(task, delivery, row, review)

    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp) / "project"
        shutil.copytree(base, folder)

        def invoke(tool, *args, stdin=None, raw=False):
            exe = tools / (tool + ".exe")
            if tool not in row["versions"]:
                row["versions"][tool] = subprocess.check_output(
                    [exe, "--version"], cwd=folder, timeout=10).decode().strip()
            proc = subprocess.run([exe, *args], cwd=folder, capture_output=True,
                                  input=stdin, encoding="utf8", timeout=60)
            row["commands"].append(dict(tool=tool, args=list(map(str, args)), exit=proc.returncode))
            if proc.returncode not in ((0,) if raw else (0, 1)):
                raise ValueError(proc.stderr[:500])
            if raw:
                return proc.stdout
            return proc.returncode, json.loads(proc.stderr if proc.returncode else proc.stdout)

        if task in ("A11", "A12"):
            proof(task, folder, delivery, row, record, invoke)
        elif task == "A13":
            export_case(folder, delivery, row, invoke)
        else:
            compare(delivery, row, invoke, tools)
