"""Trusted fixture only. Arguments are paths to ra3ts, ra3vm and ResourceHost."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def run(*args):
    p = subprocess.run([cli, *args], capture_output=True, encoding="utf-8",
                       timeout=30, cwd=root)
    assert p.returncode == 0, (p.stdout, p.stderr)
    return json.loads(p.stdout)


compiler, vm, host = [Path(p).resolve() for p in sys.argv[1:]]
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    cli = shutil.copy2(compiler, root / compiler.name)
    shutil.copy2(vm, root / vm.name)
    src = root / "main.ts"
    src.write_text('UnitCreateHelper.create_unit_at_waypoint("tank1", "TestTank", TeamEnum.Player_1, "Spawn");', encoding="utf-8")
    case = root / "scenario.json"
    spec = dict(frames=1, assertions=[dict(frame=1, path="/units/tank1/maxHealth", equals=500)])
    case.write_text(json.dumps(spec))
    snap = root / "vm snapshot.json"
    server = subprocess.Popen([host, "--fixture"], stdout=subprocess.PIPE, encoding="utf-8")
    try:
        endpoint = server.stdout.readline().strip()
        assert endpoint.startswith("pipe://")
        live = ["--resource-provider", endpoint]
        report = run("agent", "validate", src, "--ra3vm", vm, "--scenario", case,
                     *live, "--record-resources", snap, "--json")
        assert report["simulation"]["assertions"]["status"] == "passed"
        assert report["stages"]["resourceConsistency"] == "verified", report
        assert report["simulation"]["resourceConsistency"]["static"] == report["simulation"]["resourceConsistency"]["vm"]
        data = json.loads(snap.read_bytes())
        assert [row["id"] for row in data["items"]] == ["TestTank"]
        assert data["modFingerprint"] == report["context"]["modResources"]["modFingerprint"]
        assert run("run", src, "--engine", "ra3vm", "--scenario", case, *live)["status"] == "passed"
    finally:
        server.kill()
        server.wait()
    offline = ["--mod-snapshot", snap]
    assert run("resource", "get", "TestTank", *offline)["fields"]["maxHealth"] == 500
    assert run("run", src, "--engine", "ra3vm", "--scenario", case, *offline)["status"] == "passed"
    spec["things"] = [dict(name="TestTank", maxHealth=777)]
    spec["assertions"][0]["equals"] = 777
    case.write_text(json.dumps(spec))
    replay = run("agent", "validate", src, "--bundled-vm", "--scenario", case,
                 *offline, "--json")
    assert replay["simulation"]["assertions"]["status"] == "passed"
    assert replay["stages"]["resourceConsistency"] == "verified", replay
    print("SuperWB -> ra3ts -> RA3VM live, offline and scenario override passed")
