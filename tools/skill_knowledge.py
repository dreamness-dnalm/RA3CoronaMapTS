"""Validate recipe knowledge, render the offline guide and test real entry points."""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GUIDE = ROOT / "skills/ra3ts/references/recipes.md"


def require(ok, message):
    if not ok:
        raise ValueError(message)


def unique(pairs):
    result = dict(pairs)
    require(len(result) == len(pairs), "duplicate JSON key")
    return result


def read(path):
    return json.loads(path.read_text(encoding="utf8"), object_pairs_hook=unique)


def fields(name, obj, strings, arrays):
    require(isinstance(obj, dict) and set(obj) == set(strings + arrays), f"{name}: fields")
    for key in strings + arrays:
        value = [obj[key]] if key in strings else obj[key]
        require(isinstance(value, list) and value and
                all(isinstance(v, str) and v.strip() for v in value) and
                len(set(value)) == len(value), f"{name}: {key}")


def example_source(entry, root, seen):
    path = entry.resolve()
    require(path.is_relative_to((root / "examples").resolve()) and path.is_file(),
            f"missing or external example dependency: {path}")
    if path in seen:
        return ""
    seen.add(path)
    source = re.sub(r"//[^\n]*|/\*.*?\*/", "", path.read_text(encoding="utf8"), flags=re.S)
    imports = re.findall(r"""^\s*import\s+(?:\{[^}]*\}\s+from\s+)?["']([^"']+)["']""", source, re.M)
    return "\n".join([source, *(example_source((path.parent / dep).with_suffix(".ts"), root, seen)
                                for dep in imports)])


def knowledge(root=ROOT):
    api = read(root / "metadata/api.json")
    require(isinstance(api, dict) and api, "missing metadata")
    names = {line.split()[0] for line in (root / "stdlib/api.txt").read_text(
        encoding="utf8").splitlines() if line.strip()}
    reverse = {name: set() for name in api}
    recipes = []
    for path in sorted((root / "recipes").glob("*.json")):
        item = read(path)
        fields(path, item, ["id", "title", "level", "example"],
               ["keywords", "apis", "steps", "avoid", "verification"])
        key = item["id"]
        require(key == path.stem and re.fullmatch("[a-z0-9-]+", key), f"{path}: id")
        entry = root / item["example"]
        require(entry.resolve().is_relative_to((root / "examples").resolve())
                and entry.relative_to(root).as_posix() == item["example"]
                and entry.suffix == ".ts" and entry.is_file(), f"{path}: example")
        source = example_source(entry, root, set())
        for name in item["apis"]:
            require(name in api and name in names, f"{path}: unknown API {name}")
            require(re.search(r"\b" + re.escape(name) + r"\s*\(", source),
                    f"{entry}: missing call {name}")
            reverse[name].add(key)
        recipes.append(item)
    for name, item in api.items():
        fields(name, item, ["description"], ["effects", "execution", "verification", "recipes"])
        require(set(item["recipes"]) == reverse[name], f"{name}: recipe mismatch")
    return recipes, api


def render(recipes, api):
    lines = ["# 玩法配方", "", "<!-- tools/skill_knowledge.py --write 自动生成 -->", "",
             "每个示例都是独立入口。替换示例资源与玩家，合并时统一管理初始化、帧循环和订阅。", ""]
    for r in recipes:
        lines.extend([f"## {r['title']}（{r['id']}）", "",
                      f"[独立入口](../../../{r['example']}) · {r['level']} · " + " / ".join(r["keywords"]), ""])
        lines.extend(f"{i}. {step}" for i, step in enumerate(r["steps"], 1))
        lines.extend(["", "避免" + "；".join(r["avoid"]) + "。", "",
                      "验收时检查" + "；".join(r["verification"]) + "。", ""])
        for name in r["apis"]:
            info = api[name]
            lines.append(f"- `{name}` " + info["description"] +
                         "。 " + "。".join(info["execution"] + info["verification"]) + "。")
        lines.append("")
    return "\n".join(lines)


def validate_guide(write=False):
    recipes, api = knowledge()
    expected = render(recipes, api)
    if write:
        GUIDE.write_text(expected, encoding="utf8", newline="\n")
    require(GUIDE.read_text(encoding="utf8") == expected, "run python tools/skill_knowledge.py --write")
    return recipes


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--compiler", type=Path)
    args = parser.parse_args()
    items = validate_guide(args.write)
    if args.compiler:
        compiler = args.compiler.resolve(strict=True)
        with tempfile.TemporaryDirectory() as tmp:
            for item in items:
                entry = ROOT / item["example"]
                out = Path(tmp) / item["id"]
                for command in [["check", entry], ["build", entry, out]]:
                    subprocess.run([compiler, *command], check=True, cwd=ROOT, stdout=subprocess.DEVNULL)
                read(out / "manifest.json")
                print("check + build", item["id"])
    print(len(items), "recipes validated")
