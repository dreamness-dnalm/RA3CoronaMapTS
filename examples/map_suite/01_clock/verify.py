import argparse
import json
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
parser = argparse.ArgumentParser()
parser.add_argument("--vm", type=Path, required=True)
parser.add_argument("--input", type=Path, required=True)
args = parser.parse_args()
checks = []
events = []


def expect(frame, path, value):
    checks.append(dict(frame=frame, path=path, equals=value))


def run(scenario, negative=False):
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "scenario.json"
        path.write_text(json.dumps(scenario), encoding="utf-8")
        result = subprocess.run([args.vm, "run", args.input, "--lobby", HERE / "lobby.json",
                                 "--scenario", path], capture_output=True, encoding="utf-8")
    rows = [json.loads(line[7:]) for line in result.stdout.splitlines() if line.startswith("[RA3TS]")]
    errors = [r for r in rows if r["kind"] == "diagnostic"]
    summary = [r for r in rows if r["kind"] == "summary"]
    ok = (result.returncode == int(negative) and summary and
          summary[-1]["passed"] == (not negative) and
          summary[-1]["assertions"] == len(scenario["assertions"]))
    if negative:
        ok = (ok and len(errors) == 1 and errors[0]["code"] == "VM_ASSERT" and
              errors[0]["message"] == "/players/Player_1/money" and
              errors[0]["frame"] == 1 and errors[0]["actual"] == checks[0]["equals"])
    if not ok:
        raise SystemExit(str(errors or result.stdout[-800:]) + result.stderr)
    print("VM_ASSERT correctly rejected" if negative else f"PASS {len(checks)} checks")


if args.input.name == "manifest.json":
    entries = json.loads(args.input.read_text(encoding="utf-8"))
    for item in entries:
        if not (args.input.parent / item["path"]).is_file():
            raise SystemExit(f"Missing script {item['path']}")
    for item, script, once in zip(entries[-2:], ["main/init.lua", "main/frame.lua"], [True, False], strict=True):
        if (item["path"], item["enabled"], item["runOnce"], item["interval"]) != (script, True, once, 1):
            raise SystemExit(f"Invalid manifest entry {item}")
    print(f"PASS manifest ({len(entries)} scripts)")

compiler = args.vm.with_name("ra3ts.exe")
with tempfile.TemporaryDirectory() as out:
    result = subprocess.run([compiler, "build", HERE / "negative/bad.ts", out],
                            capture_output=True, encoding="utf-8")
    diagnostic = json.loads(result.stderr)
    if (not result.returncode or diagnostic["code"] != "E203" or diagnostic["line"] != 1
            or diagnostic["column"] != 23 or not diagnostic["file"].endswith("bad.ts")
            or diagnostic["found"] != '"oops"' or (Path(out) / "manifest.json").exists()):
        raise SystemExit(f"Unexpected compiler result {diagnostic}")
    print("PASS E203 bad.ts:1:23")

expect(1, "/players/Player_1/money", 500)
for frame in range(62):
    expect(frame, "/players/Player_2/money", 10017)
    if frame != 1:
        expect(frame, "/players/Player_1/money", 500 + 100 * (frame // 15))

run(dict(frames=checks[-1]["frame"], events=events, assertions=checks))
run(dict(frames=1, events=[e for e in events if e["frame"] == 1],
         assertions=[dict(checks[0], equals=-1)]), negative=True)
