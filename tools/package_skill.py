"""Assemble a portable skill from canonical docs, checked examples and API indexes."""
import argparse
import posixpath
import re
import zipfile
from pathlib import Path

if __package__:
    from .skill_knowledge import validate_guide
else:
    from skill_knowledge import validate_guide

ROOT = Path(__file__).resolve().parents[1]
SKILL = "skills/ra3ts/"
LINK = re.compile(r"\]\(([^)]+)\)")


def skill_files(version):
    validate_guide()
    regression = 'scripts/accept_buttons.py'
    sources = {SKILL + key: key for key in
               ("SKILL.md", "agents/openai.yaml", "assets/main.ts", regression)}
    for path in sorted((ROOT / SKILL / "references").glob("*.md")):
        sources[path.relative_to(ROOT).as_posix()] = "references/" + path.name
    for path in [*sorted((ROOT / "recipes").glob("*.json")), ROOT / "metadata/api.json"]:
        key = path.relative_to(ROOT).as_posix()
        sources[key] = "references/" + key
    for doc in ("LANGUAGE", "SYNTAX", "VERIFICATION", "PROJECT_CONTEXT", "OFFLINE_VM"):
        sources[doc + ".md"] = f"references/{doc.lower()}.md"
    sources["stdlib/README.md"] = "references/stdlib.md"
    for name in ("api.txt", "fields.txt", "enums.txt", "order.txt", "safety.txt",
                 "contracts.txt", "effects.txt", "resources.txt", "LICENSE", "native/engine.d.ts"):
        sources["stdlib/" + name] = "references/" + name
    for path in sorted((ROOT / "examples").rglob("*.ts")):
        key = path.relative_to(ROOT).as_posix()
        sources[key] = "references/" + key

    for path in [*sorted((ROOT / "schemas").glob("*.json")), *sorted((ROOT / "examples/vm").glob("*.json")),
                 ROOT / "examples/superwb/ra3ts/context.json", ROOT / "examples/superwb/ra3ts/ra3ts.json",
                 ROOT / "examples/resources/context.json", ROOT / "examples/resources/ra3ts.json",
                 ROOT / "examples/context/context.json", ROOT / "examples/context/ra3ts.json"]:
        key = path.relative_to(ROOT).as_posix()
        sources[key] = "references/" + key

    def rewrite(match):
        link = match[1]
        if link.startswith(("#", "https://", "http://")):
            return match[0]
        path, sep, anchor = link.partition("#")
        key = posixpath.normpath(posixpath.join(posixpath.dirname(source), path))
        if key in sources:
            url = posixpath.relpath(sources[key], posixpath.dirname(dest) or ".")
        else:
            if not (ROOT / key).exists() or key.startswith("../"):
                raise ValueError(f"Broken reference in {source}: {link}")
            kind = "tree" if (ROOT / key).is_dir() else "blob"
            url = f"https://github.com/dreamness-dnalm/RA3CoronaMapTS/{kind}/v{version}/{key}"
        return f"]({url}{sep}{anchor})"

    files = {"references/VERSION": (version + "\n").encode()}
    for source, dest in sources.items():
        data = (ROOT / source).read_bytes()
        if dest.endswith(".md"):
            data = LINK.sub(rewrite, data.decode("utf8")).encode()
        files[dest] = data
    return files


def write_skill(archive, version):
    files = skill_files(version)
    archive.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as z:
        for name, data in files.items():
            z.writestr("ra3ts/" + name, data)
    return files


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    import tomllib
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf8"))["package"]["version"]
    write_skill(args.out / "ra3ts-skill.zip", version)
