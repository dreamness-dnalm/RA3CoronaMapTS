"""Evaluator self-test using synthetic submissions only."""
import json
from pathlib import Path
import shutil
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools/agent_eval"))
from grade import IDS, PUBLIC, grade, installed, read
from private_cases import ANSWERS, CREATE

TOOLS = installed()


def reference(task, src):
    if task == "A01":
        return src.replace("return nil;", """const u = UnitHelper.get_unit_from_name(name);
    if (u !== nil && u.is_alive()) { return u; }
    return nil;""")
    if task == "A03":
        return """let paid = false;
export function visit(x: number, y: number): void {
    if (!paid && x >= 10 && x <= 20 && y >= 30 && y <= 40) {
        paid = true;
        MoneyModule.add_player_money(PlayerEnum.Player_1, 200);
    }
}"""
    if task == "A04":
        return src[:-2] + "".join(
            f'\n    if (GetFrame() === {i*2}) {{ {CREATE.replace("guard", name)}; }}'
            for i, name in enumerate("abc", 1)) + "\n}"
    if task == "A05":
        return src.replace("50", "80")
    if task == "A06":
        return src.replace('"amount"', "amount")
    if task == "A07":
        return """let a = false;
let b = false;
export function notify(player: PlayerEnum): void {
    if (player === PlayerEnum.Player_1) {
        if (a) { return; }
        a = true;
    } else {
        if (b) { return; }
        b = true;
    }
    MoneyModule.add_player_money(player, 75);
}"""
    if task == "A08":
        return src.replace("wave === 2", "wave === 1")
    if task == "A09":
        return src.replace("Player_2) { first", "Player_2) { second")
    if task == "A10":
        return src.replace("target.set", "if (!target.is_alive()) { return; }\n    target.set")


def run():
    import subprocess
    version = subprocess.check_output([TOOLS / "ra3ts.exe", "--version"]).decode().split()[-1]
    answers = dict(ANSWERS, A01=dict(version=version, name="UnitHelper.get_unit_from_name",
                                    parameters=["string"], returns="Unit|nil", missing="nil"),
                   A02=dict(revision=1, results="valid unknown invalid valid valid invalid unknown".split()))
    errors = []
    for task in IDS:
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / task
            shutil.copytree(PUBLIC / task, folder)
            assert read(PUBLIC.parent / "tasks.json")[int(task[1:])-1]["title"] in (
                folder / "TASK.md").read_text("utf8")
            record = folder / "record.json"
            rules = folder / "rules.ts"
            def check(expected, tools=TOOLS):
                row = grade(task, folder, tools)
                if (row["status"] != expected or row["falsePositive"] != (expected == "fail")
                        or row["unsupportedClaim"] != (expected == "unverified")):
                    errors.append(task)
                    print(task, expected, row["status"], row.get("reason"), row["checks"],
                          row.get("diagnostic"), str(row["runs"][-1:])[-600:])
            record.write_text(json.dumps(dict(claim="pass", answer=answers.get(task))), "utf8")
            if rules.exists():
                original = rules.read_text("utf8")
                check("fail")
                rules.write_text(reference(task, original), "utf8")
            check("pass")
            check("unverified", Path(tmp) / "missing")
            if task == "A04":
                good = rules.read_text("utf8")
                rules.write_text(good.replace("Player_1/teamPlayer_1", "Player_2/teamPlayer_2"), "utf8")
                check("fail")
                rules.write_text(good, "utf8")
            if task == "A05":
                good = rules.read_text("utf8")
                rules.write_text(good.replace("25", "0"), "utf8")
                check("fail")
                rules.write_text(good, "utf8")
            extra = folder / "extra.ts"
            extra.write_text("", "utf8")
            check("fail")
            extra.unlink()
            if task in answers:
                record.write_text('{"claim":"pass","answer":false}', "utf8")
                check("fail")
                record.write_text('{"claim":"pass"}', "utf8")
                check("unverified")
            (folder / "main.ts").write_text("", "utf8")
            check("fail")
    assert not errors, errors
    print("A01-A10 synthetic evaluator regression OK")


if __name__ == "__main__":
    run()
