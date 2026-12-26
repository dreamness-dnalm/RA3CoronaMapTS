"""Offline release checks. Set RA3_STAGE to a trusted, already staged test package."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

from package_ra3 import LOCK, crate_version, hashes, verify

PACK = Path(__file__).with_name("package_ra3.py").resolve()
ROOT = Path(__file__).resolve().parents[1]


def write_lock(folder, **overrides):
    data = {
        "schemaVersion": 1,
        "lua": "embedded",
        "redistributable": False,
        "versions": {"ra3ts": crate_version(), "ra3vm": crate_version(),
                     "ra3viewer": crate_version(), "z3": "Z3 version test"},
        "sha256": hashes(folder),
    }
    data.update(overrides)
    if "versions" in overrides:
        data["versions"] = overrides["versions"]
    (folder / LOCK).write_text(json.dumps(data, indent=2, sort_keys=True), "utf8")
    data["sha256"] = hashes(folder)
    (folder / LOCK).write_text(json.dumps(data, indent=2, sort_keys=True), "utf8")
    return data


def fake_bundle(folder):
    files = {
        "ra3ts.exe": b"ra3ts",
        "ra3vm.exe": b"ra3vm",
        "ra3viewer.exe": b"ra3viewer",
        "z3.exe": b"z3",
        "support.json": b"{}",
        "skills/ra3ts/SKILL.md": b"skill",
        "licenses/LICENSE": (ROOT / "LICENSE").read_bytes(),
        "licenses/COPYING": (ROOT / "COPYING").read_bytes(),
        "licenses/COPYING.LESSER": (ROOT / "COPYING.LESSER").read_bytes(),
        "licenses/stdlib.txt": (ROOT / "stdlib/LICENSE").read_bytes(),
        "licenses/Lua.txt": (ROOT / "vendor/lua/COPYRIGHT").read_bytes(),
        "licenses/Z3.txt": b"z3 license",
        "licenses/RA3VM-Lua.txt": (ROOT / "vendor/lua/COPYRIGHT").read_bytes(),
        "licenses/Lua-modifications.txt": (ROOT / "tools/Lua-modifications.txt").read_bytes(),
    }
    for name, content in files.items():
        path = folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)
    return write_lock(folder)


class Packaging(unittest.TestCase):
    def test_license_required(self):
        with tempfile.TemporaryDirectory() as tmp:
            result = subprocess.run([sys.executable, PACK, "--staging", tmp], capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(b"--vm-license", result.stderr)
            self.assertFalse((Path(tmp) / "tools/ra3").exists())

    def test_viewer_required(self):
        with tempfile.TemporaryDirectory() as tmp:
            result = subprocess.run(
                [sys.executable, PACK, "--staging", tmp, "--internal-test"], capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("--ra3viewer".encode(), result.stderr)
            self.assertFalse((Path(tmp) / "tools/ra3").exists())


class Manifest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.bin = Path(tmp.name) / "tools/ra3"
        self.bin.mkdir(parents=True)
        fake_bundle(self.bin)

    def test_verify_internal_bundle(self):
        info = verify(self.bin)
        self.assertEqual(info["versions"]["ra3viewer"], crate_version())
        self.assertFalse(info["redistributable"])

    def test_missing_viewer(self):
        (self.bin / "ra3viewer.exe").unlink()
        with self.assertRaises(ValueError):
            verify(self.bin)

    def test_missing_manifest_viewer_version(self):
        data = json.loads((self.bin / LOCK).read_text("utf8"))
        del data["versions"]["ra3viewer"]
        (self.bin / LOCK).write_text(json.dumps(data), "utf8")
        with self.assertRaises(ValueError):
            verify(self.bin)

    def test_viewer_hash_mismatch(self):
        with (self.bin / "ra3viewer.exe").open("ab") as fh:
            fh.write(b"tamper")
        with self.assertRaises(ValueError):
            verify(self.bin)

    def test_version_mismatch(self):
        data = json.loads((self.bin / LOCK).read_text("utf8"))
        data["versions"]["ra3viewer"] = "0.1.0"
        data["sha256"] = hashes(self.bin)
        (self.bin / LOCK).write_text(json.dumps(data), "utf8")
        with self.assertRaises(ValueError):
            verify(self.bin)

    def test_internal_not_redistributable(self):
        info = verify(self.bin)
        self.assertIs(info["redistributable"], False)
        data = json.loads((self.bin / LOCK).read_text("utf8"))
        data["redistributable"] = True
        (self.bin / LOCK).write_text(json.dumps(data), "utf8")
        with self.assertRaises(ValueError):
            verify(self.bin)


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
        verify_cmd = [sys.executable, PACK, "--staging", self.cwd, "--verify"]
        data = self.call(*verify_cmd)
        self.call(*verify_cmd, "--manifest-sha256", data["sha256"])
        with (self.bin / "ra3vm.exe").open("ab") as f:
            f.write(b"test")
        self.assertNotEqual(subprocess.run(verify_cmd, cwd=self.cwd, capture_output=True).returncode, 0)
        self.assertIn("ra3vm.exe", self.call(self.ts, "run", self.entry, "--engine", "ra3vm",
                                            ok=False)["message"])

    def test_viewer_tamper(self):
        verify_cmd = [sys.executable, PACK, "--staging", self.cwd, "--verify"]
        self.call(*verify_cmd)
        with (self.bin / "ra3viewer.exe").open("ab") as f:
            f.write(b"test")
        self.assertNotEqual(subprocess.run(verify_cmd, cwd=self.cwd, capture_output=True).returncode, 0)
        self.assertIn("ra3viewer.exe", self.call(self.ts, "run", self.entry, "--engine", "ra3vm",
                                                ok=False)["message"])

    def test_missing_lock_versions_block_runtime(self):
        data = json.loads((self.bin / LOCK).read_text("utf8"))
        del data["versions"]["ra3viewer"]
        (self.bin / LOCK).write_text(json.dumps(data), "utf8")
        self.call(self.ts, "run", self.entry, "--engine", "ra3vm", ok=False)


if __name__ == "__main__":
    unittest.main()
