"""Build and install the local development tools. Never publish this internal bundle."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import uuid
import zipfile

from package_ra3 import ROOT, LOCK, crate_version, hashes, probe_output, require, verify
from release_bundle import HOST_RA3, locate_z3


def find_z3(dest, user):
    class Args:
        z3 = None
        z3_license = None
    for path in [dest, HOST_RA3, *(sorted(user.glob("*"), reverse=True) if user.is_dir() else [])]:
        if (path / "z3.exe").is_file() and (path / "licenses/Z3.txt").is_file():
            return path / "z3.exe", path / "licenses/Z3.txt"
    return locate_z3(Args)


def resolve_vm_tools(vm):
    version = crate_version()
    ra3vm = vm / "target/core/release/ra3vm.exe"
    viewer = vm / "viewer/target/release/ra3viewer.exe"
    require(ra3vm.is_file(), f"缺少 {ra3vm}")
    require(viewer.is_file(), f"缺少 {viewer}")
    for exe, prefix in ((ra3vm, "ra3vm"), (viewer, "ra3viewer")):
        code, text, err = probe_output(exe, "--version")
        require(code == 0 and text == f"{prefix} {version}",
                f"{exe} --version 必须是 {prefix} {version}，实际为 {text or err}")
    lua = vm / "vendor/lua/COPYRIGHT"
    require(lua.is_file(), f"缺少 {lua}")
    return ra3vm, viewer, lua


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
    version = crate_version()
    ra3vm, viewer, lua = resolve_vm_tools(vm)
    z3, z3_license = find_z3(dest if dest.exists() else HOST_RA3, user)
    subprocess.run(["cargo", "build", "--release", "--locked"], cwd=ROOT, check=True)
    with tempfile.TemporaryDirectory() as tmp:
        stage = Path(tmp)
        out = stage / "bundle"
        subprocess.run([sys.executable, ROOT / "tools/release_bundle.py",
                        "--vm-root", vm, "--ra3vm", ra3vm, "--ra3viewer", viewer,
                        "--vm-lua-copyright", lua, "--z3", z3, "--z3-license", z3_license,
                        "--out", out, "--internal-test", "--skip-build"], check=True)
        report = json.loads((out / "ra3ts-bundle.json").read_text("utf8"))
        require(report["redistributable"] is False, "本机安装只接受内部联合包")
        require(report["versions"]["ra3ts"] == report["versions"]["ra3vm"]
                == report["versions"]["ra3viewer"] == version, "联合包版本不符")
        archive = Path(report["zip"])
        require(hashlib.sha256(archive.read_bytes()).hexdigest() == report["zipSha256"],
                "联合 ZIP SHA-256 不符")
        extract = stage / "extract"
        with zipfile.ZipFile(archive) as z:
            z.extractall(extract)
        joint = extract / f"ra3ts-{version}-windows-x86_64"
        lock = joint / LOCK
        digest = verify(joint)["sha256"]
        require(digest == report["toolsLockSha256"], "联合包清单摘要与 ra3ts-bundle.json 不符")
        tag = uuid.uuid4().hex
        changed = []
        try:
            for src, path in [(joint, user / version), (joint, dest)]:
                path.parent.mkdir(parents=True, exist_ok=True)
                if path.exists() and hashes(path) == hashes(src):
                    if (path / LOCK).read_bytes() == lock.read_bytes():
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
            print(verify(user / version, digest))
            sample = dest / "skills/ra3ts/references/examples/vm"
            for exe in [dest / "ra3ts.exe", user / version / "ra3ts.exe"]:
                subprocess.run([exe, "--version"], check=True)
            for folder in (dest, user / version):
                for tool, prefix in (("ra3vm", "ra3vm"), ("ra3viewer", "ra3viewer")):
                    code, text, err = probe_output(folder / f"{tool}.exe", "--version")
                    if code or text != f"{prefix} {version}":
                        raise RuntimeError(f"{folder / tool} --version 失败: {text or err}")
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
