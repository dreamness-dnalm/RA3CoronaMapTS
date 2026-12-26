"""Exercise the packaged TS with the actual compiler and its embedded Lua host."""
import argparse
import json
import subprocess
import tempfile
from pathlib import Path

if __package__:
    from .package_skill import skill_files
else:
    from package_skill import skill_files


def run_gameplay_cases(compiler, root):
    def run(name, source, frames=3, expected=None, fail=False):
        path = root / (name + ".ts")
        path.write_text(source, encoding="utf8")
        result = subprocess.run([compiler, "run", path, str(frames)], capture_output=True,
                                encoding="utf8", timeout=60)
        output = result.stdout + result.stderr
        if fail:
            if not result.returncode or '"E501"' not in output or "unsupported mock condition: INVALID" not in output:
                raise AssertionError((name, output))
        elif result.returncode or (expected and output.count(expected) != 1):
            raise AssertionError((name, result.returncode, output))
        print("OK", name)

    run("cooldown-test", """
import { claimReward } from "./gameplay/cooldown";
assert(!claimReward(PlayerEnum.Player_1, 10, 0));
assert(claimReward(PlayerEnum.Player_1, 10, 2));
assert(!claimReward(PlayerEnum.Player_1, 10, 2));
assert(claimReward(PlayerEnum.Player_2, 20, 3));
frame {
    if (GetFrame() === 1) {
        assert(!claimReward(PlayerEnum.Player_1, 10, 2));
    } else if (GetFrame() === 2) {
        assert(claimReward(PlayerEnum.Player_1, 10, 2));
        assert(!claimReward(PlayerEnum.Player_2, 20, 3));
    } else {
        assert(claimReward(PlayerEnum.Player_2, 20, 3));
        assert(MoneyModule.get_player_money(PlayerEnum.Player_1) === 20);
        assert(MoneyModule.get_player_money(PlayerEnum.Player_2) === 40);
    }
}
""")
    run("team-test", """
import { reinforce } from "./gameplay/reinforcement";
declare function mockUnitTeam(name: string): string;
assert(reinforce("newUnit", ThingEnum.SovietMiner, "Player_1/Reserve", "Entry") !== nil);
assert(mockUnitTeam("newUnit") === "Player_1/Reserve");
assert(reinforce("newUnit", ThingEnum.SovietMiner, TeamEnum.Player_1, "Entry") === nil);
assert(reinforce("lost", ThingEnum.SovietMiner, TeamEnum.Player_1, "Missing") === nil);
assert(reinforce("bad", ThingEnum.SovietMiner, "Player_1", "Entry") === nil);
assert(reinforce("bad", ThingEnum.SovietMiner, "Player_1/", "Entry") === nil);
""")
    run("button-test", """
import "./recipes/top-button";
declare function mockTopClick(player: string, slot: number): number;
assert(mockTopClick("Player_2", 1) === 0);
assert(mockTopClick("Player_1", 2) === 0);
TopButtonModule.set_button_enabled(1, false, PlayerEnum.Player_1);
assert(mockTopClick("Player_1", 1) === 0);
TopButtonModule.set_button_enabled(1, true, PlayerEnum.Player_1);
TopButtonModule.set_button_visible(1, false, nil);
assert(mockTopClick("Player_1", 1) === 0);
TopButtonModule.set_button_visible(1, true, nil);
assert(mockTopClick("Player_1", 1) === 1);
""", expected="slot 1")
    run("rebind-test", """
import { bindTopButton, unbindTopButton } from "./gameplay/top-button";
declare function mockTopClick(player: string, slot: number): number;
let hits = 0;
function previous(event: MapEvent): void { hits = hits + 100; }
function updated(event: MapEvent): void { hits = hits + 1; }
bindTopButton(PlayerEnum.Player_1, 1, "a", "old", previous);
bindTopButton(PlayerEnum.Player_1, 1, "b", "new", updated);
bindTopButton(PlayerEnum.Player_2, 1, "a", "other", previous);
bindTopButton(PlayerEnum.Player_1, 2, "a", "another", previous);
assert(mockTopClick("Player_1", 1) === 1);
assert(hits === 0);
frame {
    assert(hits === 1);
    if (GetFrame() === 1) {
        unbindTopButton(PlayerEnum.Player_1, 1);
        assert(mockTopClick("Player_1", 1) === 1);
    }
}
""")
    run("dialog-test", """
import "./recipes/dialog";
declare function mockChoose(player: string, index: number): number;
assert(mockChoose("Player_2", 1) === 0);
assert(mockChoose("Player_1", 3) === 0);
assert(mockChoose("Player_1", 2) === 1);
assert(mockChoose("Player_1", 1) === 0);
""", expected="choice received")
    area = """
declare function mockSetInside(name: string, area: string, inside: number): void;
"""
    run("area-test", 'import "./recipes/area";' + area + """
frame {
    if (GetFrame() === 1) {
        assert(MoneyModule.get_player_money(PlayerEnum.Player_1) === 0);
        mockSetInside("guard", "Goal", 1);
    } else {
        assert(MoneyModule.get_player_money(PlayerEnum.Player_1) === 200);
        if (GetFrame() === 2) { mockSetInside("guard", "Goal", 0); }
        if (GetFrame() === 3) { mockSetInside("guard", "Goal", 1); }
    }
}
""", 5)
    for outcome in ("VICTORY", "DEFEAT"):
        enter = 'if (GetFrame() === 899) { mockSetInside("guard", "Goal", 1); }' if outcome == "VICTORY" else ""
        run("end-" + outcome, 'import "./recipes/victory";' + area + """
declare function mockOutcome(): string|nil;
declare function mockOutcomeCount(): number;
frame {
    """ + enter + """
    if (GetFrame() < 900) {
        assert(mockOutcomeCount() === 0);
    } else {
        assert(mockOutcomeCount() === 1);
        assert(mockOutcome() === """ + json.dumps(outcome) + """);
    }
}
""", 902)
    run("unsupported", 'EvaluateCondition("INVALID");', fail=True)


def validate_scenarios(compiler, root):
    for name, scenario, count in (("rewards", "rewards", 10), ("purchase", "purchase", 8),
                                  ("purchase", "purchase-wrong", 1)):
        negative = scenario.endswith("-wrong")
        result = subprocess.run([compiler, "agent", "validate", f"vm/{name}.ts",
                                 "--bundled-vm", "--scenario", f"vm/{scenario}.json", "--json"],
                                cwd=root, capture_output=True, encoding="utf8", timeout=60)
        report = json.loads(result.stderr if result.returncode else result.stdout)
        sim = report.get("simulation", {})
        assertions = sim.get("assertions", {})
        if (result.returncode != int(negative) or sim.get("exitCode") != int(negative)
                or sim.get("status") != ("failed" if negative else "passed")
                or assertions.get("requested") != count
                or assertions.get("status") != ("unverified" if negative else "passed")):
            raise AssertionError((scenario, report.get("diagnostics"), assertions))
        if negative and not any(e.get("code") == "VM_ASSERT" and e.get("frame") == 3
                                and e.get("message") == "/players/Player_2/money"
                                and e.get("actual") == 100 and e.get("expected") == 0
                                for e in sim["events"]):
            raise AssertionError("Missing expected deadline counterexample")
        print("OK", scenario, report["context"]["version"], sim["status"], assertions)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--compiler", required=True, type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        for name, data in skill_files("0.0.0").items():
            if name == "references/gameplay.md":
                demo = data.decode("utf8").replace("\r\n", "\n").split("```ts\n", 1)[1].split("```", 1)[0]
            if name.startswith("references/examples/"):
                target = root / name.removeprefix("references/examples/")
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(data)
        compiler = args.compiler.resolve(strict=True)
        (root / "main.ts").write_text(demo, encoding="utf8")
        subprocess.run([compiler, "run", root / "main.ts", "31"], check=True, timeout=60)
        validate_scenarios(compiler, root)
        run_gameplay_cases(compiler, root)
