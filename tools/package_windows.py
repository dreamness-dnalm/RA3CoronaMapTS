"""Wrap a verified joint tools/ra3 directory into the Windows ZIP."""
import argparse
import hashlib
import json
import re
import shutil
import tempfile
import zipfile
from pathlib import Path

from package_ra3 import LOCK, crate_version, require, rewrite_lock, verify
from package_skill import write_skill

root = Path(__file__).resolve().parents[1]
DOCS = ("README.md", "LANGUAGE.md", "SYNTAX.md", "VERIFICATION.md", "DESIGN.md",
        "PROJECT_CONTEXT.md", "OFFLINE_VM.md")


def zip_name(version):
    require(re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version), "Unexpected ra3ts version")
    return f"ra3ts-{version}-windows-x86_64"


def extra_files():
    files = {}
    for path in sorted((root / "examples").rglob("*.ts")):
        files[path.relative_to(root).as_posix()] = path
    for path in [*sorted((root / "schemas").glob("*.json")), root / "examples/vm/scenario.json",
                 root / "examples/superwb/ra3ts/context.json", root / "examples/superwb/ra3ts/ra3ts.json",
                 root / "examples/resources/context.json", root / "examples/resources/ra3ts.json",
                 root / "examples/context/context.json", root / "examples/context/ra3ts.json"]:
        files[path.relative_to(root).as_posix()] = path
    return files


def wrap(bundle, dest):
    bundle = Path(bundle).resolve()
    dest = Path(dest).resolve()
    verify(bundle)
    require(not dest.exists(), f"拒绝覆盖 {dest}")
    dest.parent.mkdir(parents=True, exist_ok=True)
    shutil.copytree(bundle, dest)
    version = json.loads((dest / LOCK).read_text("utf8"))["versions"]["ra3ts"]
    require(version == crate_version(), "联合目录版本与本仓库不符")
    prefix = f"https://github.com/dreamness-dnalm/RA3CoronaMapTS/blob/v{version}/"
    for doc in DOCS:
        text = (root / doc).read_text(encoding="utf8")
        text = re.sub(r"\]\(((?:src|stdlib|tools|vendor)/[^)]+)\)", rf"]({prefix}\1)", text)
        (dest / doc).write_text(text, encoding="utf8")
    for item, path in extra_files().items():
        target = dest / item
        target.parent.mkdir(parents=True, exist_ok=True)
        if not target.exists():
            shutil.copyfile(path, target)
    return rewrite_lock(dest)


def write_sums(out, paths):
    sums = Path(out) / "SHA256SUMS.txt"
    with sums.open("wb") as fh:
        for path in paths:
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            fh.write(f"{digest}  {path.name}\n".encode())
            print(path, path.stat().st_size, digest)
    return sums


def package(staging, out, skill=True):
    staging = Path(staging).resolve()
    out = Path(out).resolve()
    bundle = staging / "tools/ra3"
    info = verify(bundle)
    version = info["versions"]["ra3ts"]
    name = zip_name(version)
    out.mkdir(parents=True, exist_ok=True)
    archive = out / (name + ".zip")
    require(not archive.exists(), f"拒绝覆盖 {archive}")
    with tempfile.TemporaryDirectory(dir=out) as tmp:
        wrapped = Path(tmp) / name
        wrap(bundle, wrapped)
        skill_zip = out / "ra3ts-skill.zip"
        if skill:
            write_skill(skill_zip, version)
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
            for path in sorted(wrapped.rglob("*")):
                if path.is_file():
                    z.write(path, f"{name}/{path.relative_to(wrapped).as_posix()}")
        artifacts = [archive]
        if skill:
            artifacts.append(skill_zip)
        sums = write_sums(out, artifacts)
        wrapped_info = verify(wrapped)
    return {"zip": str(archive), "sha256sums": str(sums), "versions": wrapped_info["versions"],
            "redistributable": wrapped_info["redistributable"],
            "toolsLockSha256": wrapped_info["sha256"], "zipSha256": hashlib.sha256(archive.read_bytes()).hexdigest(),
            "name": name}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--staging", type=Path, required=True,
                        help="已通过 package_ra3.py --verify 的目录，内含 tools/ra3")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--no-skill", action="store_true")
    args = parser.parse_args()
    try:
        print(json.dumps(package(args.staging, args.out, skill=not args.no_skill), ensure_ascii=False))
    except (OSError, ValueError, KeyError, TypeError) as e:
        parser.error(str(e))


if __name__ == "__main__":
    main()
