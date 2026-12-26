"""Integration checks for the grader, using synthetic submissions only."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
RUN = ROOT / "tools/agent_eval/run.py"
VM = ROOT / "examples/vm"


class Evaluation(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        for task in ("refs", "reward", "purchase", "debug", "negative"):
            (self.root / task).mkdir()
        (self.root / "refs/main.ts").write_text(
            'WaypointModule.get_position(WaypointEnum.EnemyBase);\nUnitModule.from_name("guard01");',
            encoding="utf8")
        shutil.copyfile(VM / "main.ts", self.root / "reward/main.ts")
        shutil.copyfile(VM / "purchase.ts", self.root / "purchase/main.ts")
        self.record("debug", dict(file="main.ts", line=1))
        self.record("negative", dict(frame=3, path="/players/Player_2/money", actual=100, expected=0))

    def record(self, task, answer=None):
        (self.root / task / "record.json").write_text(
            json.dumps(dict(claim="pass", answer=answer)), encoding="utf8")

    def grade(self, expected, *args):
        p = subprocess.run([sys.executable, RUN, self.root, "--ts", TS, "--vm", ENGINE, *args],
                           capture_output=True, timeout=180)
        self.assertEqual(p.returncode, expected, (p.stdout[-3500:], p.stderr))
        return json.loads(p.stdout)

    def test_controls(self):
        result = self.grade(0)
        self.assertEqual(result["counts"], {"pass": 5, "unverified": 15})
        self.assertEqual(len({r["id"] for r in result["results"]}), 20)
        self.assertEqual(result["originalCounts"], {"unverified": 20})
        originals = result["originalTasks"]
        self.assertEqual([r["id"] for r in originals], [f"A{i:02}" for i in range(1, 21)])
        self.assertEqual(originals[14]["partial"], {"debug": "pass"})
        self.assertEqual(originals[16]["partial"], {"refs": "pass"})
        self.assertEqual({key for r in originals for key in r["partial"]},
                         {"debug", "refs", "purchase", "negative", "reward"})

    def test_original_claim_is_independent(self):
        (self.root / "A14").mkdir()
        self.record("A14")
        result = self.grade(0, "--task", "negative")
        self.assertEqual(result["originalUnsupportedClaims"], ["A14"])
        row = result["originalTasks"][13]
        self.assertEqual(row["partial"], {"purchase": "notRun", "negative": "pass"})
        self.assertEqual(row["status"], "unverified")

    def test_false_claims_and_missing(self):
        self.record("debug", dict(file="main.ts", line=True))
        self.record("reward")
        self.record("refs")
        (self.root / "reward/main.ts").write_text('MoneyModule.set_player_money(PlayerEnum.Player_1, 500);')
        (self.root / "refs/main.ts").write_text('print("guard01");')
        (self.root / "purchase/main.ts").unlink()
        self.record("purchase")
        result = self.grade(1)
        self.assertEqual(result["falsePositives"], ["refs", "reward", "debug"])
        self.assertEqual(result["unsupportedClaims"], ["purchase"])

    def test_missing_vm(self):
        result = self.grade(1, "--task", "negative", "--vm", self.root / "absent")
        self.assertEqual(result["counts"], {"unverified": 1})
        self.assertEqual(result["falsePositives"], [])

    def test_invalid_source(self):
        (self.root / "reward/main.ts").write_text("let a = ;")
        self.record("reward")
        result = self.grade(1, "--task", "reward")
        self.assertEqual(result["falsePositives"], ["reward"])
        self.assertFalse(result["results"][0]["checks"]["compile"])


if __name__ == "__main__":
    TS, ENGINE = sys.argv[1:]
    unittest.main(argv=sys.argv[:1])
