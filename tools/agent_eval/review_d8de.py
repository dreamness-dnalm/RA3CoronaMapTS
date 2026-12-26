"""Run trusted trial scripts only in a fresh tree. Never execute recorded argv."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
TRIAL = HERE / "trial_d8de"


def read(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


class Review(unittest.TestCase):
    def test_replay(self):
        config = read(Path(os.environ["LOCALAPPDATA"]) / "RA3SuperWB/dev-tools.json")
        tools = Path(config["editor"]).parent / "tools/ra3"
        baseline = read(TRIAL / "evidence.json")
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / "tools/agent_eval"
            copy = folder / TRIAL.name
            copy.mkdir(parents=True)
            for name in ("run.py", "tasks.json", "exercises.json"):
                shutil.copyfile(HERE / name, folder / name)
            for name in ("replay.py", "test_trial.py"):
                shutil.copyfile(TRIAL / name, copy / name)
            for name in ("context", "vm"):
                shutil.copytree(HERE.parents[1] / "examples" / name, root / "examples" / name)
            python = [sys.executable, "-B", "-X", "utf8"]
            for args in (["replay.py", tools], ["test_trial.py"]):
                subprocess.run(python + args, cwd=copy, check=True, timeout=300)
            current = read(copy / "evidence.json")
            self.assertEqual(current.keys(), baseline.keys())
            for tool in ("ra3ts", "ra3vm"):
                print(tool, current[tool]["output"], current[tool]["sha256"],
                      "same binary", current[tool]["sha256"] == baseline[tool]["sha256"])
            for key, old in baseline.items():
                new = current[key]
                for field in ("expected", "source", "scenario", "context", "roster"):
                    self.assertEqual(new.get(field), old.get(field), (key, field))
                self.assertEqual(new["exit"], old["expected"], key)
                if "scenario" in old:
                    self.assertEqual(new["output"], old["output"], key)
                    events = new["output"][:-1]
                    observed = [(e["frame"], e["name"], e["data"]) if e["kind"] == "assert"
                                else (e["expectedFrame"], e["path"], e["expected"])
                                for e in events]
                    self.assertCountEqual(observed, [(a["frame"], a["path"], a["equals"])
                                                     for a in old["scenario"]["assertions"]], key)
            for data in (baseline, current):
                self.audit(data)
            self.probe(root, tools / "ra3ts.exe", current)

    def audit(self, data):
        self.assertFalse(data["A02"]["output"]["complete"])
        self.assertEqual([t["value"] for t in data["A02"]["output"]["items"]], ["Mod_Tank"])
        for name in ("Mod_Tank", "UnknownTrialTank"):
            refs = data["A02 " + name]["output"]["references"]
            self.assertEqual([r["kind"] for r in refs], ["waypoint"])
        for key, count in (("A11", 9), ("A12 old", 5), ("A12", 9)):
            self.assertEqual(data[key]["output"]["solverChecks"], count)
        event = data["A15"]["output"]["events"][0]
        self.assertEqual((event["buildMatch"], event["record"]["luaLine"],
                          Path(event["source"]["file"]).name, event["source"]["line"]),
                         ("matched", 2, "main.ts", 1))
        trees = data["A19"]["scenario"]["units"]
        self.assertEqual(len(trees), 18)
        self.assertEqual({(t["x"], t["y"]) for t in trees},
                         {(x, y) for x in range(20, 181, 20) for y in (30, 70)})

    def probe(self, root, ts, data):
        def negative(source, args, code):
            (root / "main.ts").write_text(source, encoding="utf8")
            p = subprocess.run([ts, *args], cwd=root, capture_output=True, timeout=60)
            print(code, p.returncode, "stdout/stderr bytes", len(p.stdout), len(p.stderr))
            self.assertEqual(p.returncode, 1)
            diagnostic = json.loads(p.stderr or p.stdout)
            self.assertEqual(diagnostic["code"], code)

        negative(data["A01"]["source"].replace("guard !== nil", "guard"),
                 ["check", "main.ts"], "E212")
        ctx = data["A17"]["context"]
        self.assertTrue(ctx["players"]["complete"])
        ctx["players"]["items"] = [p for p in ctx["players"]["items"] if p["value"] != "Player_1"]
        (root / "context.json").write_text(json.dumps(ctx), encoding="utf8")
        negative(data["A20"]["source"],
                 ["agent", "references", "main.ts", "--context", "context.json", "--json"],
                 "CTX102")


if __name__ == "__main__":
    unittest.main()
