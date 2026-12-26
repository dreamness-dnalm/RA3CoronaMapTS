"""Build and install the local development tools. Never publish this internal bundle."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib
import uuid
import zipfile

from package_ra3 import ROOT, LOCK, hashes, verify


def install():
    config = Path(os.environ["LOCALAPPDATA"]) / "RA3SuperWB/dev-tools.json"
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--vm", type=Path)
    parser.add_argument("--editor", type=Path, help="SuperWB host executable")
    args = parser.parse_args()
    saved = json.loads(config.read_text("utf8")) if config.exists() else {}
    if not (args.vm or saved.get("vm")) or not (args.editor or saved.get("editor")):
        parser.error("First use requires --vm REPO --editor HOST.exe")
    vm = Path(args.vm or saved["vm"]).resolve(strict=True)
    editor = Path(args.editor or saved["editor"]).resolve(strict=True)
    if not editor.is_file() or editor.suffix.lower() != ".exe":
        parser.error("Invalid editor executable")
    user = Path(os.environ["APPDATA"]) / "RA3SuperWB/ra3ts"
    dest = editor.parent / "tools/ra3"
    source = next(p for p in [dest, *sorted(user.glob("*"), reverse=True)]
                  if (p / "z3.exe").is_file() and (p / "licenses/Z3.txt").is_file())
    deps = ["--z3", source / "z3.exe", "--z3-license", source / "licenses/Z3.txt"]
    for repo, target in [(ROOT, "target"), (vm, "target/core"), (vm / "viewer", "target")]:
        subprocess.run(["cargo", "build", "--release", "--locked", "--target-dir", target],
                       cwd=repo, check=True)
    with tempfile.TemporaryDirectory() as tmp:
        stage = Path(tmp)
        bundle = stage / "tools/ra3"
        compiler = ROOT / "target/release/ra3ts.exe"
        subprocess.run([sys.executable, ROOT / "tools/package_ra3.py", "--staging", stage,
                        "--internal-test", "--ra3ts", compiler, "--ra3vm",
                        vm / "target/core/release/ra3vm.exe", "--vm-lua-copyright",
                        vm / "vendor/lua/COPYRIGHT", *deps], check=True, stdout=subprocess.DEVNULL)
        lock = bundle / LOCK
        data = json.loads(lock.read_text("utf8"))
        version = data["versions"]["ra3ts"]
        data["versions"]["ra3viewer"] = tomllib.loads(
            (vm / "viewer/Cargo.toml").read_text("utf8"))["package"]["version"]
        shutil.copy2(vm / "viewer/target/release/ra3viewer.exe", bundle)
        data["sha256"] = hashes(bundle)
        lock.write_text(json.dumps(data, indent=2, sort_keys=True), "utf8")
        digest = verify(bundle)["sha256"]
        subprocess.run([sys.executable, ROOT / "tools/package_windows.py", "--out", stage,
                        *deps], check=True, stdout=subprocess.DEVNULL)
        name = f"ra3ts-{version}-windows-x86_64"
        with zipfile.ZipFile(stage / (name + ".zip")) as z:
            z.extractall(stage)
        tag = uuid.uuid4().hex
        changed = []
        try:
            for src, path in [(stage / name, user / version), (bundle, dest)]:
                path.parent.mkdir(parents=True, exist_ok=True)
                if path.exists() and hashes(path) == hashes(src):
                    if path != dest or (path / LOCK).read_bytes() == lock.read_bytes():
                        continue
                new = path.with_name(path.name + ".stage-" + tag)
                old = path.with_name(path.name + ".backup-" + tag)
                shutil.copytree(src, new)
                if hashes(new) != hashes(src):
                    raise RuntimeError("Copy mismatch")
                if path.exists():
                    path.rename(old)
                    print("Backup:", old)
                changed.append((path, old, new))
                new.rename(path)
            print(verify(dest, digest))
            sample = dest / "skills/ra3ts/references/examples/vm"
            for exe in [dest / "ra3ts.exe", user / version / "ra3ts.exe"]:
                subprocess.run([exe, "--version"], check=True)
            result = json.loads(subprocess.check_output(
                [dest / "ra3ts.exe", "run", sample / "main.ts", "--engine", "ra3vm",
                 "--scenario", sample / "scenario.json"], cwd=stage))
            if result["assertions"] != {"requested": 3, "status": "passed"}:
                raise RuntimeError(result)
            print(result["assertions"])
        except BaseException:
            for path, old, new in reversed(changed):
                if path.exists():
                    path.rename(new)
                if old.exists():
                    old.rename(path)
            raise
    config.parent.mkdir(parents=True, exist_ok=True)
    config.write_text(json.dumps(dict(vm=str(vm), editor=str(editor), ts=str(ROOT))), "utf8")


if __name__ == "__main__":
    install()
