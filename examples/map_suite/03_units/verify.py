"""Run the installed RA3VM against a compiled manifest or exported MapIR."""
import argparse
import json
from pathlib import Path
import subprocess


def check(condition, detail):
    if not condition:
        raise AssertionError(detail)


def verify(rpc, mapped):
    initial = rpc("step", frames=1)
    scout, target = (initial["units"][name] for name in ("Scout", "Target"))
    check(scout["id"] != target["id"], "duplicate ID")
    for slot, unit in enumerate((scout, target), 1):
        check(unit["owner"] == f"Player_{slot}", unit)
        check(initial["unitsById"][str(unit["id"])] == unit, unit)
        if mapped:
            check((unit["x"], unit["y"]) == (slot * 1000 - 500, 500), unit)
    if not mapped:
        print("SKIP start coordinates (MapIR waypoints required)")
    moved = rpc("step", frames=14)["units"]["Scout"]
    check((moved["x"], moved["y"]) == (1100, 500), moved)
    for hp in (60, 20):
        world = rpc("step", frames=15)
        check(world["units"]["Target"]["health"] == hp, world["units"]["Target"])
        check(world["unitsById"][str(target["id"])]["health"] == hp, hp)
    check("Target" in rpc("step", frames=14)["units"], "early death")
    end = rpc("step", frames=1)
    check("Target" not in end["units"] and str(target["id"]) not in end["unitsById"], "stale target")
    check(end["units"]["Scout"] == moved, "scout changed")
    check(rpc("seek", frame=45)["units"] == world["units"], "rewind mismatch")
    check(rpc("step", frames=15)["units"] == end["units"], "replay mismatch")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--vm", required=True)
    parser.add_argument("--input", type=Path, required=True)
    args = parser.parse_args()
    source = args.input.resolve()
    data = json.loads(source.read_text(encoding="utf-8-sig"))
    mapped = isinstance(data, dict)
    if not mapped:
        check(isinstance(data, list) and data, "empty manifest")
        for entry in data:
            check((source.parent / entry["path"]).is_file(), entry)
            check(all(k in entry for k in ("enabled", "runOnce", "interval")), entry)
    lobby = json.loads(Path(__file__).with_name("lobby.json").read_text(encoding="utf-8-sig"))
    with subprocess.Popen([args.vm, "serve"], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, encoding="utf-8") as vm:
        def rpc(method, **params):
            request = dict(jsonrpc="2.0", id=1, method=method, params=params)
            vm.stdin.write(json.dumps(request) + "\n")
            vm.stdin.flush()
            reply = json.loads(vm.stdout.readline())
            check("error" not in reply, reply.get("error"))
            result = reply["result"]
            for log in result["logs"]:
                check(log["kind"] not in ("error", "unsupported", "assertionFailed"), log)
            expected = params.get("frame", 0) if method != "step" else rpc.frame + params["frames"]
            rpc.frame = result["frame"]
            check(rpc.frame == expected, (method, expected, rpc.frame))
            return result["world"]

        try:
            rpc("load", path=str(source), lobby=lobby)
            verify(rpc, mapped)
        finally:
            vm.stdin.close()
    check(vm.returncode == 0, vm.returncode)
    print("PASS", source)


if __name__ == "__main__":
    main()

