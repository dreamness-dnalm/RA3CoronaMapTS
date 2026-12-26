"""Run with python tools/test_skill_knowledge.py from the repository."""
import json
import posixpath
import shutil
import tempfile
import unittest
from pathlib import Path

if __package__:
    from .package_skill import LINK, skill_files
    from .skill_knowledge import ROOT, knowledge, validate_guide
else:
    from package_skill import LINK, skill_files
    from skill_knowledge import ROOT, knowledge, validate_guide


class SkillTests(unittest.TestCase):
    def test_portable(self):
        files = skill_files("0.0.0")
        items = validate_guide()
        self.assertTrue({"area", "cooldown", "dialog", "economy", "events", "spawn",
                         "top-button", "victory", "waves"} <= {r["id"] for r in items})
        self.assertIn("references/metadata/api.json", files)
        for module in ("cooldown", "reinforcement", "top-button"):
            key = f"examples/gameplay/{module}.ts"
            self.assertEqual(files["references/" + key], (ROOT / key).read_bytes())
        for item in items:
            self.assertEqual(item, json.loads(files[f"references/recipes/{item['id']}.json"]))
            self.assertEqual(files["references/" + item["example"]], (ROOT / item["example"]).read_bytes())
        for path, data in files.items():
            if path.endswith(".md"):
                for link in LINK.findall(data.decode()):
                    if not link.startswith(("#", "https://", "http://")):
                        target = posixpath.join(posixpath.dirname(path), link.split("#")[0])
                        self.assertIn(posixpath.normpath(target), files.keys(), path + " " + link)

    def test_invalid_data(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for folder in ("metadata", "recipes", "examples"):
                shutil.copytree(ROOT / folder, root / folder)
            (root / "stdlib").mkdir()
            shutil.copy(ROOT / "stdlib/api.txt", root / "stdlib/api.txt")
            knowledge(root)
            path = root / "recipes/area.json"
            item = json.loads(path.read_text(encoding="utf8"))
            for change in ({"apis": ["Bogus.api"]}, {"example": "../outside.ts"},
                           {"avoid": []}, {"keywords": "bad"}, {"id": "wrong"},
                           {"apis": item["apis"][:1]}, {"example": "examples/events.ts"}):
                with self.subTest(change=change), self.assertRaises(ValueError):
                    path.write_text(json.dumps(item | change), encoding="utf8")
                    knowledge(root)


if __name__ == "__main__":
    unittest.main()
