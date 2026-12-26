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


def click(frame, slot):
    events.append(dict(frame=frame, kind="topClick", player=f"Player_{slot}", index=1))


def choose(frame, slot, option):
    events.append(dict(frame=frame, kind="dialog", player=f"Player_{slot}", id=8, index=option))


click(1, 1)
click(1, 1)
choose(2, 1, 2)
click(3, 2)
choose(4, 2, 1)
click(15, 1)
click(16, 1)
click(17, 2)
click(18, 2)
choose(19, 1, 1)

expect(1, "/players/Player_1/money", 10250)
for slot, first in [(1, 1), (2, 3)]:
    button = f"/topButtons/Player_{slot}:1"
    expect(0, button + "/texture", "Portrait_SovietHarvester_big")
    expect(0, f"/topVisible/Player_{slot}", 1)
    for frame in range(20):
        count = int(frame >= first) + int(frame >= first + 15)
        expect(frame, f"/players/Player_{slot}/money", 10000 + 250 * count)
        expect(frame, button + "/enabled", int(frame < first or frame == first + 14))
    dialog = f"/dialogs/choice/Player_{slot}/open"
    expect(first, dialog, 1)
    expect(first + 1, dialog, 0)
    expect(first + 15, dialog, 1)
expect(19, "/gameOver/frame", 19)
expect(19, "/gameOver/kind", "VICTORY")
expect(19, "/gameOver/player", "Player_1")

run(dict(frames=checks[-1]["frame"], events=events, assertions=checks))
run(dict(frames=1, events=[e for e in events if e["frame"] == 1],
         assertions=[dict(checks[0], equals=-1)]), negative=True)
