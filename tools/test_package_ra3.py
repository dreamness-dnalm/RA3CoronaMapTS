"""Offline release checks. Set RA3_STAGE to a trusted, already staged test package."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

PACK = Path(__file__).with_name("package_ra3.py").resolve()


class Packaging(unittest.TestCase):
    def test_license_required(self):
        with tempfile.TemporaryDirectory() as tmp:
            result = subprocess.run([sys.executable, PACK, "--staging", tmp], capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(b"--vm-license", result.stderr)
            self.assertFalse((Path(tmp) / "tools/ra3").exists())


@unittest.skipUnless(os.getenv("RA3_STAGE"), "requires trusted RA3_STAGE")
class Offline(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.cwd = Path(tmp.name)
        self.bin = self.cwd / "tools/ra3"
        shutil.copytree(Path(os.environ["RA3_STAGE"]) / "tools/ra3", self.bin)
        self.ts = self.bin / "ra3ts.exe"
        self.entry = self.bin / "skills/ra3ts/references/examples/vm/main.ts"

    def call(self, *args, ok=True):
        p = subprocess.run(args, cwd=self.cwd, capture_output=True, timeout=60,
                           env=dict(os.environ, PATH=str(self.bin)))
        self.assertEqual(p.returncode == 0, ok, p.stderr[:1000])
        return json.loads(p.stdout if ok else p.stderr)

    def test_engines_and_pins(self):
        result = self.call(self.ts, "agent", "validate", self.entry, "--bundled-vm",
                           "--scenario", self.entry.with_name("scenario.json"), "--json")
        self.assertEqual(result["simulation"]["assertions"]["status"], "passed")
        self.assertIn("hostFunctions:GetFrame", result["simulation"]["coverage"]["known"])
        report = self.call(self.ts, "run", self.entry, "--engine", "ra3vm", "--frames", "0")
        self.assertEqual(report["assertions"]["status"], "none")
        self.assertEqual(report["events"][-1]["frame"], 0)
        self.call(self.ts, "agent", "validate", self.entry, "--bundled-vm",
                  "--ra3vm", self.bin / "ra3vm.exe", "--json", ok=False)
        self.call(self.ts, "agent", "validate", self.entry, "--bundled-vm",
                  "--frames", "1", "--scenario", self.entry.with_name("scenario.json"), "--json", ok=False)
        source = self.cwd / "dynamic.ts"
        source.write_text('let action = "PLAYER_GIVE_MONEY";\nframe { ExecuteAction(action, "Player_1", 1); }', "utf8")
        dynamic = self.call(self.ts, "run", source, "--engine", "ra3vm", "0", ok=False)
        self.assertEqual(dynamic["status"], "unsupported")
        self.assertTrue(dynamic["coverage"]["dynamic"])
        for tool in ("ra3ts", "ra3vm"):
            (self.cwd / "ra3ts.json").write_text(json.dumps(
                dict(schemaVersion=1, toolVersions={tool: "999.0.0"})), "utf8")
            self.call(self.ts, "run", self.entry, "--engine", "ra3vm", ok=False)

    def test_tamper(self):
        verify = [sys.executable, PACK, "--staging", self.cwd, "--verify"]
        data = self.call(*verify)
        self.call(*verify, "--manifest-sha256", data["sha256"])
        with (self.bin / "ra3vm.exe").open("ab") as f:
            f.write(b"test")
        self.assertNotEqual(subprocess.run(verify, cwd=self.cwd, capture_output=True).returncode, 0)
        self.assertIn("ra3vm.exe", self.call(self.ts, "run", self.entry, "--engine", "ra3vm",
                                            ok=False)["message"])


if __name__ == "__main__":
    unittest.main()
