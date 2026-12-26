"""Run the installed RA3VM against a compiled manifest or exported MapIR."""
import argparse
import json
from pathlib import Path
import subprocess


def check(condition, detail):
    if not condition:
        raise AssertionError(detail)


def verify(rpc, mapped):
    slots = range(1, 9)
    start = rpc("step", frames=7)
    after = rpc("step", frames=1)
    for i in slots:
        name = f"Player_{i}"
        p = after["players"][name]
        check(start["players"][name]["money"] == 10000, name)
        check(p["money"] == (8888 if i == 8 else 10000), p)
        check(p["alliance"] == 2 - i % 2, p)
        for j in slots:
            expected = "ALLIES" if i % 2 == j % 2 else "ENEMIES"
            check(p["relationships"][f"Player_{j}"] == expected, (i, j))
        if mapped:
            check(f"BASE_FLAG_{i}" in start["units"],
                  f"Missing BASE_FLAG_{i}. Check Normal starts and playableFactions.startingBuilding")
            base = start["units"][f"BASE_FLAG_{i}"]
            check(base["owner"] == name, base)
            check(start["lobby"]["players"][str(i)]["startingBuildingId"] == base["id"], base)
            check((base["x"], base["y"]) == (500 + (i-1)%4*1000, 500 if i <= 4 else 3500), base)
    if not mapped:
        check("gameOver" not in rpc("step", frames=67), "unexpected terminal")
        print("SKIP yards, elimination and terminal replay (Normal MapIR starts required)")
        return

    def boundary(frame, alive):
        world = rpc("step", frames=frame - rpc.frame)
        check("gameOver" not in world, frame)
        for i in slots:
            check((f"BASE_FLAG_{i}" in world["units"]) == (i in alive), (frame, i))
            check("result" not in world["players"][f"Player_{i}"], (frame, i))
        return world

    boundary(59, slots)
    boundary(60, (1, 3, 5, 7, 8))
    boundary(73, (1, 3, 5, 7, 8))
    before = boundary(74, (1, 3, 5, 7))
    end = rpc("step", frames=1)
    over = end["gameOver"]
    check((over["frame"], over["kind"], over["reason"]) == (75, "VICTORY", "lastAlliance"), over)
    for i in slots:
        check(end["players"][f"Player_{i}"]["result"] == ("victory" if i%2 else "defeat"), i)
    check(rpc("seek", frame=74) == before, "rewind mismatch")
    check(rpc("step", frames=1) == end, "terminal replay mismatch")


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

