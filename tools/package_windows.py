"""Build the Windows runtime ZIP from a locked release build and a licensed Z3 binary."""
import argparse
import hashlib
import re
import subprocess
import zipfile
from pathlib import Path

from package_skill import write_skill

root = Path(__file__).resolve().parents[1]


def package():
    parser = argparse.ArgumentParser()
    parser.add_argument("--z3", type=Path, required=True)
    parser.add_argument("--z3-license", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    exe = root / "target/release/ra3ts.exe"
    version = subprocess.check_output([exe, "--version"], text=True).strip().split()[1]
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        parser.error("Unexpected ra3ts version")
    name = f"ra3ts-{version}-windows-x86_64"
    args.out.mkdir(parents=True, exist_ok=True)
    archive = args.out / (name + ".zip")
    files = {"ra3ts.exe": exe, "z3.exe": args.z3, "licenses/Z3.txt": args.z3_license,
             "licenses/stdlib.txt": root / "stdlib/LICENSE",
             "licenses/Lua.txt": root / "vendor/lua/COPYRIGHT"}
    for item in ("LICENSE", "COPYING", "COPYING.LESSER"):
        files["licenses/" + item] = root / item
    for path in sorted((root / "examples").rglob("*.ts")):
        files[path.relative_to(root).as_posix()] = path

    for path in [*sorted((root / "schemas").glob("*.json")), root / "examples/vm/scenario.json",
                 root / "examples/superwb/ra3ts/context.json", root / "examples/superwb/ra3ts/ra3ts.json",
                 root / "examples/resources/context.json", root / "examples/resources/ra3ts.json",
                 root / "examples/context/context.json", root / "examples/context/ra3ts.json"]:
        files[path.relative_to(root).as_posix()] = path

    skill = args.out / "ra3ts-skill.zip"
    resources = write_skill(skill, version)
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for item, data in resources.items():
            z.writestr(f"{name}/skills/ra3ts/{item}", data)
        for item, path in files.items():
            z.write(path, f"{name}/{item}")
        for doc in ("README.md", "LANGUAGE.md", "SYNTAX.md", "VERIFICATION.md", "DESIGN.md", "PROJECT_CONTEXT.md", "OFFLINE_VM.md"):
            text = (root / doc).read_text(encoding="utf8")
            prefix = f"https://github.com/dreamness-dnalm/RA3CoronaMapTS/blob/v{version}/"
            text = re.sub(r"\]\(((?:src|stdlib|tools|vendor)/[^)]+)\)", rf"]({prefix}\1)", text)
            z.writestr(f"{name}/{doc}", text)
    with (args.out / "SHA256SUMS.txt").open("wb") as sums:
        for path in (archive, skill):
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            sums.write(f"{digest}  {path.name}\n".encode())
            print(path, path.stat().st_size, digest)


if __name__ == "__main__":
    package()
