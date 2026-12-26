"""Check the four trusted local test maps without changing the editor projects."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def run(*args):
    subprocess.run(args, check=True, timeout=120)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--maps", type=Path, default=Path("E:/ai_workspace/ra3_nw_workspace/RA3VM测试地图"))
    parser.add_argument("--cli", type=Path, default=Path.home() /
                        "orca/workspaces/Ra3NewWorld/对接ra3ts-2/src/Ra3SuperWbCli/bin/Debug/net10.0/ra3superwb-cli.exe")
    args = parser.parse_args()
    config = Path(os.environ["LOCALAPPDATA"]) / "RA3SuperWB/dev-tools.json"
    tools = Path(json.loads(config.read_text(encoding="utf-8-sig"))["editor"]).parent / "tools/ra3"
    ts = tools / "ra3ts.exe"
    for name in ("01_clock", "02_buttons", "03_units", "04_alliance"):
        project = args.maps.resolve() / name
        source = project / "source"
        print(name, flush=True)
        with tempfile.TemporaryDirectory(prefix=name) as tmp:
            out = Path(tmp) / "build"
            run(ts, "check", source / "main.ts")
            run(ts, "build", source / "main.ts", out)
            for entry in ("manifest.json", ".ra3msln", ".map"):
                print(name, entry, flush=True)
                path = out / entry
                if entry.startswith("."):
                    path = Path(tmp) / (name + entry + ".ir.json")
                    run(args.cli, "export-ir", project / (name + entry), path, "--vm-bundle", tools)
                run(sys.executable, "-B", source / "verify.py", "--vm", tools / "ra3vm.exe", "--input", path)
    print("PASS 4 maps x 3 inputs")


if __name__ == "__main__":
    main()
