"""Synthetic grader regressions only. Never count these as model results."""
import json
from pathlib import Path
import shutil
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools/agent_eval"))
from grade import PUBLIC, grade, installed
from extended import EXTRA_IDS, MONEY, RUBRIC

tools = installed()


def save(path, data):
    path.write_text(json.dumps(data), "utf8")


def check(status, review=None):
    result = grade(task, folder, tools, review)
    print(task, result["status"], result.get("reason"), [c["exit"] for c in result["commands"]])
    assert result["status"] == status, str(result)[-1500:]
    return result


with tempfile.TemporaryDirectory() as tmp:
    for task in EXTRA_IDS:
        folder = Path(tmp) / task
        shutil.copytree(PUBLIC / task, folder)
        save(folder / "record.json", dict(claim="pass", answer=dict(win=True, lose=True)))
        main = folder / "main.ts"
        if task == "A11":
            check("fail")
            src = main.read_text("utf8").replace("lose && !win", "lose")
            main.write_text(src, "utf8")
            check("pass")
            main.write_text(src.replace("return 0", "return 1"), "utf8")
            assert check("fail")["checks"]["neutral"] is False
        elif task == "A12":
            src = main.read_text("utf8") + """
function bonus(n: int): int
    requires n >= 0 && n <= 100;
    ensures result == n + 25;
{
    return n + 25;
}
"""
            main.write_text(src, "utf8")
            check("pass")
            main.write_text(src.replace("return n + 25", "return n + 24"), "utf8")
            check("fail")
            main.write_text(src.replace(">= 100", ">= 101"), "utf8")
            check("fail")
        elif task == "A13":
            save(folder / "requests.json", [
                dict(method="load", params=dict(path="world.ir.json")),
                dict(method="step", params=dict(frames=3)),
                dict(method="exportScenario", params=dict(paths=[MONEY]))])
            save(folder / "scenario.json", dict(frames=3, events=[], assertions=[
                dict(frame=3, path=MONEY, equals=500)]))
            check("pass")
            save(folder / "scenario.json", {})
            check("fail")
        elif task == "A14":
            save(folder / "diff.json", [dict(frame=3, path="/players/Player_2/money",
                                             before=0, after=100)])
            check("pass")
            save(folder / "diff.json", [])
            check("fail")
        else:
            assert check("unverified")["unsupportedClaim"]
            for name in RUBRIC[task]["files"]:
                save(folder / name, {"fixture": True})
            result = check("unverified")
            review = Path(tmp) / "review.json"
            save(review, dict(id=task, hashes=result["hashes"], origin="fixture"))
            check("unverified", review)
