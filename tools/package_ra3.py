"""Stage trusted local binaries. Verification never starts programs."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import time
import tomllib

from package_skill import ROOT, skill_files

LOCK = "tools.lock.json"
VERSION = re.compile(r"\d+\.\d+\.\d+(?:[-+][\w.+-]+)?")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def crate_version():
    return tomllib.loads((ROOT / "Cargo.toml").read_text("utf8"))["package"]["version"]


def hashes(folder):
    result = {}
    for p in sorted(folder.rglob("*")):
        require(not p.is_symlink() and not getattr(p, "is_junction", lambda: False)(), str(p))
        if p.is_file() and p != folder / LOCK:
            result[p.relative_to(folder).as_posix()] = hashlib.sha256(p.read_bytes()).hexdigest()
    return result


def versions_aligned(versions, expected=None):
    ts, vm, viewer = versions.get("ra3ts"), versions.get("ra3vm"), versions.get("ra3viewer")
    require(isinstance(ts, str) and isinstance(vm, str) and isinstance(viewer, str),
            "工具清单缺少 versions.ra3ts / ra3vm / ra3viewer")
    require(VERSION.fullmatch(ts) and VERSION.fullmatch(vm) and VERSION.fullmatch(viewer),
            "工具版本无效")
    require(ts == vm == viewer, "ra3ts、ra3vm、ra3viewer 版本必须一致")
    require(expected is None or ts == expected, "工具版本与本仓库不符")
    return ts


def verify(folder, digest=None):
    path = folder / LOCK
    raw = path.read_bytes()
    actual = hashlib.sha256(raw).hexdigest()
    require(not digest or digest == actual, "工具清单 SHA-256 不符")
    data = json.loads(raw)
    required = {"ra3ts.exe", "ra3vm.exe", "ra3viewer.exe", "z3.exe", "licenses/LICENSE",
                "licenses/COPYING", "licenses/COPYING.LESSER", "licenses/stdlib.txt",
                "licenses/Lua.txt", "licenses/Z3.txt", "skills/ra3ts/SKILL.md", "support.json",
                "licenses/RA3VM-Lua.txt", "licenses/Lua-modifications.txt"}
    if data["lua"] == "external":
        required.add("lua4.exe")
    if data["redistributable"]:
        required.add("licenses/RA3VM.txt")
    versions_aligned(data.get("versions") or {})
    require("ra3viewer.exe" in data.get("sha256", {}), "工具清单缺少 ra3viewer.exe")
    require(data["schemaVersion"] == 1 and data["lua"] in ("embedded", "external")
            and required <= data["sha256"].keys() and hashes(folder) == data["sha256"],
            "文件缺失、被改动或包含额外文件")
    return {"manifest": str(path), "sha256": actual, "versions": data["versions"],
            "redistributable": data["redistributable"]}


def rewrite_lock(folder):
    path = folder / LOCK
    data = json.loads(path.read_text("utf8"))
    data["sha256"] = hashes(folder)
    path.write_text(json.dumps(data, indent=2, sort_keys=True), "utf8")
    return verify(folder)


def probe_output(exe, *argv, timeout=60):
    proc = subprocess.run([exe, *argv], capture_output=True, timeout=timeout)
    return proc.returncode, proc.stdout.decode("utf8", "replace").strip(), proc.stderr.decode("utf8", "replace")


def stage(args, dest):
    require(args.vm_license or args.internal_test, "发行包必须提供 --vm-license")
    require(args.ra3viewer, "必须提供 --ra3viewer")
    require(not dest.exists(), f"拒绝覆盖 {dest}")
    dest.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=dest.parent) as tmp:
        work = Path(tmp)
        out = work / "ra3"
        files = {"ra3ts.exe": args.ra3ts, "ra3vm.exe": args.ra3vm, "ra3viewer.exe": args.ra3viewer,
                 "z3.exe": args.z3,
                 "licenses/RA3VM-Lua.txt": args.vm_lua_copyright,
                 "licenses/Lua-modifications.txt": ROOT / "tools/Lua-modifications.txt",
                 "licenses/Z3.txt": args.z3_license, "licenses/Lua.txt": ROOT / "vendor/lua/COPYRIGHT",
                 "licenses/stdlib.txt": ROOT / "stdlib/LICENSE"}
        for item in ("LICENSE", "COPYING", "COPYING.LESSER"):
            files["licenses/" + item] = ROOT / item
        if args.lua4:
            files["lua4.exe"] = args.lua4
        if args.vm_license:
            files["licenses/RA3VM.txt"] = args.vm_license
        for name, src in files.items():
            require(src and Path(src).is_file() and Path(src).stat().st_size, f"缺少 {name}")
            (out / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, out / name)
        env = dict(os.environ, PATH=str(out), RA3TS_Z3=str(out / "z3.exe"),
                   RA3VM_LUA4=str(out / "lua4.exe"))

        def run(tool, *argv):
            proc = subprocess.run([out / (tool + ".exe"), *argv], cwd=work, env=env,
                                  capture_output=True, timeout=60)
            return proc.returncode, proc.stdout.decode("utf8").strip(), proc.stderr.decode("utf8", "replace")

        def probe(*argv):
            code, text, err = run(*argv)
            require(code == 0, f"{argv}: {err}")
            return text

        ts = crate_version()
        require(probe("ra3ts", "--version") == "ra3ts " + ts, "编译器与本仓库版本不符")
        features = json.loads(probe("ra3ts", "capabilities", "--json"))["features"]
        require(all(features.get(k) is True for k in ("bundledVm", "vmSupport", "toolVersions")),
                "编译器缺少同目录 VM 功能")
        code, vm, _ = run("ra3vm", "--version")
        if code:
            require(args.legacy_vm_version and args.legacy_vm_sha256 ==
                    hashlib.sha256((out / "ra3vm.exe").read_bytes()).hexdigest(),
                    "旧 VM 需要已核实的 --legacy-vm-version 和 --legacy-vm-sha256")
            vm = args.legacy_vm_version
        else:
            vm = vm.removeprefix("ra3vm ")
        require(VERSION.fullmatch(vm), "VM 版本无效")
        viewer_code, viewer_text, viewer_err = run("ra3viewer", "--version")
        require(viewer_code == 0, f"ra3viewer --version: {viewer_err}")
        require(viewer_text == "ra3viewer " + ts, "ra3viewer 版本必须等于 ra3viewer " + ts)
        viewer = viewer_text.removeprefix("ra3viewer ")
        require(vm == ts == viewer, "ra3ts、ra3vm、ra3viewer 版本必须一致")
        z3 = probe("z3", "-version")
        require(z3.startswith("Z3 version "), "Z3 版本探测失败")
        support = json.loads(probe("ra3vm", "support", "--json"))
        require(support.get("schemaVersion") == 1, "不支持此 VM 能力表")
        (out / "support.json").write_text(json.dumps(support, ensure_ascii=False), "utf8")
        for name, content in skill_files(ts).items():
            path = out / "skills/ra3ts" / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
        lock = dict(schemaVersion=1, versions=dict(ra3ts=ts, ra3vm=vm, ra3viewer=viewer, z3=z3),
                    lua="external" if args.lua4 else "embedded", redistributable=not args.internal_test,
                    vmVersionSource="legacy-hash" if code else "--version", sha256=hashes(out))
        (out / LOCK).write_text(json.dumps(lock, indent=2, sort_keys=True), "utf8")
        example = out / "skills/ra3ts/references/examples/vm"
        project = work / "ra3ts.json"
        project.write_text(json.dumps(dict(schemaVersion=1, toolVersions=dict(ra3ts=ts, ra3vm=vm))), "utf8")
        result = json.loads(probe("ra3ts", "run", example / "main.ts", "--engine", "ra3vm",
                                  "--scenario", example / "scenario.json"))
        require(result["assertions"] == {"requested": 3, "status": "passed"}, "联合验收失败")
        verify(out)
        # Windows may briefly retain handles after the executable probes.
        for attempt in range(9):
            try:
                out.rename(dest)
                break
            except PermissionError as exc:
                if getattr(exc, "winerror", None) not in (5, 32) or dest.exists() or attempt == 8:
                    raise
                time.sleep(0.1 * (attempt + 1))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--staging", type=Path, required=True)
    for name in ("ra3ts", "ra3vm", "ra3viewer", "z3", "z3-license", "vm-license", "vm-lua-copyright", "lua4"):
        p.add_argument("--" + name, type=Path)
    for name in ("legacy-vm-version", "legacy-vm-sha256", "manifest-sha256"):
        p.add_argument("--" + name)
    p.add_argument("--internal-test", action="store_true")
    p.add_argument("--verify", action="store_true")
    args = p.parse_args()
    dest = args.staging.resolve() / "tools/ra3"
    try:
        if not args.verify:
            require(not args.manifest_sha256, "--manifest-sha256 仅用于 --verify")
            require(args.ra3viewer, "必须提供 --ra3viewer")
            stage(args, dest)
        print(json.dumps(verify(dest, args.manifest_sha256), ensure_ascii=False))
    except (OSError, ValueError, KeyError, TypeError, subprocess.TimeoutExpired) as e:
        p.error(str(e))


if __name__ == "__main__":
    main()
