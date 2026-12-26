"""Build the joint ra3ts + ra3vm + ra3viewer Windows bundle."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from package_ra3 import ROOT, crate_version, probe_output, require, verify
from package_windows import package as wrap_zip

HOST_RA3 = Path(r"D:\Program Files\godot\Godot_v4.8-stable_mono_win64\tools\ra3")


def locate_vm_root(path):
    root = Path(path).resolve(strict=True)
    require(root.is_dir(), f"RA3VM 工作树不存在 {root}")
    return root


def locate_tools(args):
    vm_root = locate_vm_root(args.vm_root) if args.vm_root else None
    ra3vm = Path(args.ra3vm).resolve() if args.ra3vm else None
    viewer = Path(args.ra3viewer).resolve() if args.ra3viewer else None
    lua = Path(args.vm_lua_copyright).resolve() if args.vm_lua_copyright else None
    if vm_root:
        ra3vm = ra3vm or (vm_root / "target/core/release/ra3vm.exe")
        viewer = viewer or (vm_root / "viewer/target/release/ra3viewer.exe")
        lua = lua or (vm_root / "vendor/lua/COPYRIGHT")
    require(ra3vm and ra3vm.is_file(), "缺少 ra3vm.exe，请提供 --ra3vm 或 --vm-root")
    require(viewer and viewer.is_file(), "缺少 ra3viewer.exe，请提供 --ra3viewer 或 --vm-root")
    require(lua and lua.is_file(), "缺少 RA3VM Lua 版权文件")
    return ra3vm, viewer, lua


def locate_z3(args):
    z3 = Path(args.z3).resolve() if args.z3 else None
    license_path = Path(args.z3_license).resolve() if args.z3_license else None
    candidates = []
    if z3 and license_path:
        return z3, license_path
    host = HOST_RA3
    user = Path(os.environ.get("APPDATA", "")) / "RA3SuperWB/ra3ts"
    candidates.append(host)
    if user.is_dir():
        candidates.extend(sorted((p for p in user.glob("*") if p.is_dir()), reverse=True))
    for folder in candidates:
        exe, lic = folder / "z3.exe", folder / "licenses/Z3.txt"
        if exe.is_file() and lic.is_file():
            return z3 or exe, license_path or lic
    require(False, "缺少 z3.exe 或 licenses/Z3.txt")


def ensure_compiler(skip_build):
    exe = ROOT / "target/release/ra3ts.exe"
    version = crate_version()
    if not skip_build or not exe.is_file():
        subprocess.run(["cargo", "build", "--release", "--locked"], cwd=ROOT, check=True)
    require(exe.is_file(), "缺少 target/release/ra3ts.exe")
    code, text, err = probe_output(exe, "--version")
    require(code == 0 and text == "ra3ts " + version, f"ra3ts --version 失败: {text or err}")
    return exe


def probe_tool(exe, prefix, version):
    code, text, err = probe_output(exe, "--version")
    require(code == 0 and text == f"{prefix} {version}",
            f"{prefix} --version 必须是 {prefix} {version}，实际为 {text or err}")


def bundle(args):
    version = crate_version()
    internal = args.internal_test or not args.vm_license
    require(internal or args.vm_license, "正式包必须提供 --vm-license")
    require(not args.vm_license or args.vm_license.is_file() or internal, "缺少 --vm-license 文件")
    if args.vm_license:
        require(args.vm_license.is_file(), f"缺少 {args.vm_license}")
    ra3vm, viewer, lua = locate_tools(args)
    z3, z3_license = locate_z3(args)
    probe_tool(ra3vm, "ra3vm", version)
    probe_tool(viewer, "ra3viewer", version)
    compiler = Path(args.ra3ts).resolve() if args.ra3ts else ensure_compiler(args.skip_build)
    if args.ra3ts:
        probe_tool(compiler, "ra3ts", version)
    out = Path(args.out).resolve()
    if out.exists():
        require(args.force, f"拒绝覆盖 {out}，如需重打请加 --force")
        shutil.rmtree(out)
    out.mkdir(parents=True)
    with tempfile.TemporaryDirectory(dir=out) as tmp:
        stage = Path(tmp) / "stage"
        cmd = [sys.executable, ROOT / "tools/package_ra3.py", "--staging", stage,
               "--ra3ts", compiler, "--ra3vm", ra3vm, "--ra3viewer", viewer,
               "--vm-lua-copyright", lua, "--z3", z3, "--z3-license", z3_license]
        if internal:
            cmd.append("--internal-test")
        else:
            cmd.extend(["--vm-license", args.vm_license])
        if args.lua4:
            cmd.extend(["--lua4", args.lua4])
        subprocess.run(cmd, check=True)
        staged = verify(stage / "tools/ra3")
        require(staged["redistributable"] is (not internal), "redistributable 标记不符")
        wrapped = wrap_zip(stage, out, skill=not args.no_skill)
        dest = out / "tools/ra3"
        extract = Path(tmp) / wrapped["name"]
        shutil.unpack_archive(wrapped["zip"], Path(tmp))
        shutil.copytree(extract, dest)
        info = verify(dest)
    require(info["versions"]["ra3ts"] == info["versions"]["ra3vm"] == info["versions"]["ra3viewer"] == version,
            "联合包三工具版本不一致")
    require(info["redistributable"] is False if internal else info["redistributable"] is True,
            "内部包不得标成可再发行" if internal else "正式包 redistributable 必须为 true")
    report = {
        "zip": wrapped["zip"],
        "zipName": Path(wrapped["zip"]).name,
        "zipSha256": wrapped["zipSha256"],
        "toolsLockSha256": info["sha256"],
        "versions": {k: info["versions"][k] for k in ("ra3ts", "ra3vm", "ra3viewer")},
        "redistributable": info["redistributable"],
        "bundle": str(dest),
        "sha256sums": wrapped["sha256sums"],
    }
    report_path = out / "ra3ts-bundle.json"
    report_path.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", "utf8")
    for path in (Path(wrapped["zip"]), Path(wrapped["sha256sums"]), report_path, dest):
        print(path.resolve())
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--vm-root", type=Path, help="RA3VM 工作树，用于定位 ra3vm/ra3viewer")
    parser.add_argument("--ra3vm", type=Path)
    parser.add_argument("--ra3viewer", type=Path)
    parser.add_argument("--ra3ts", type=Path)
    parser.add_argument("--z3", type=Path)
    parser.add_argument("--z3-license", type=Path)
    parser.add_argument("--vm-lua-copyright", type=Path)
    parser.add_argument("--vm-license", type=Path)
    parser.add_argument("--lua4", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--internal-test", action="store_true", default=False)
    parser.add_argument("--skip-build", action="store_true")
    parser.add_argument("--force", action="store_true")
    parser.add_argument("--no-skill", action="store_true")
    args = parser.parse_args()
    if not args.vm_license:
        args.internal_test = True
    try:
        bundle(args)
    except (OSError, ValueError, KeyError, TypeError, subprocess.CalledProcessError,
            subprocess.TimeoutExpired) as e:
        parser.error(str(e))


if __name__ == "__main__":
    main()
