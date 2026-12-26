use serde_json::{Value, json};
use std::{fs, process::Command};
fn run(args: &[&str], ok: bool) -> Value {
    let o = Command::new(env!("CARGO_BIN_EXE_ra3ts"))
        .args(args)
        .arg("--json")
        .output()
        .unwrap();
    assert_eq!(
        o.status.success(),
        ok,
        "{args:?} {} {}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    serde_json::from_slice(if ok { &o.stdout } else { &o.stderr }).unwrap()
}
fn fixture(name: &str, src: &str) -> String {
    let dir = format!("target/agent-test-{}-{name}", std::process::id());
    fs::create_dir_all(&dir).unwrap();
    let file = format!("{dir}/main.ts");
    fs::write(&file, src).unwrap();
    file
}
#[test]
#[ignore = "Set RA3VM_EXE to a trusted VM with mapWorld support"]
fn verify_map_suite() {
    let exe = std::env::var("RA3VM_EXE").unwrap();
    let main = fixture("world-suite", include_str!("../examples/vm/main.ts"));
    let dir = std::path::Path::new(&main).parent().unwrap();
    let project = dir.join("ra3ts.json");
    let map = dir.join("map.json");
    let scenario = dir.join("scenario.json");
    fs::write(
        &project,
        r#"{"schemaVersion":1,"entry":"main.ts","outDir":"dist"}"#,
    )
    .unwrap();
    let original =
        r#"{"schemaVersion":1,"players":[{"name":"Player_1"},{"name":"Player_2","money":731}],"scripts":[{"invalid":true}]}"#;
    fs::write(&map, original).unwrap();
    let mut spec: Value =
        serde_json::from_str(include_str!("../examples/vm/scenario.json")).unwrap();
    spec["requires"] = json!({"players":["Player_1"]});
    for a in spec["assertions"].as_array_mut().unwrap() {
        a["requirementId"] = json!("reward-once");
    }
    spec["assertions"].as_array_mut().unwrap().push(json!({
        "frame":3,"path":"/players/Player_2/money","equals":731,"requirementId":"reward-once"
    }));
    fs::write(&scenario, spec.to_string()).unwrap();
    let v = run(
        &[
            "agent",
            "verify",
            "--project",
            project.to_str().unwrap(),
            "--map-ir",
            map.to_str().unwrap(),
            "--scenario",
            scenario.to_str().unwrap(),
            "--scenario",
            scenario.to_str().unwrap(),
            "--strict",
            "--ra3vm",
            &exe,
        ],
        true,
    );
    assert_eq!(v["worldLoaded"], true);
    assert_eq!(v["verification"], "passed");
    assert_eq!(v["scenarios"][1]["requirementIds"], json!(["reward-once"]));
    assert_eq!(fs::read_to_string(&scenario).unwrap(), spec.to_string());
    assert_eq!(fs::read_to_string(&map).unwrap(), original);
    assert!(!dir.join("dist").exists());
}

#[test]
fn verify_map_preflight_before_vm() {
    let main = fixture("world-preflight", "frame {}");
    let dir = std::path::Path::new(&main).parent().unwrap();
    let project = dir.join("ra3ts.json");
    let map = dir.join("map.json");
    let scenario = dir.join("scenario.json");
    fs::write(
        &project,
        r#"{"schemaVersion":1,"entry":"main.ts","outDir":"dist"}"#,
    )
    .unwrap();
    fs::write(&map, r#"{"schemaVersion":1}"#).unwrap();
    let original = r#"{"frames":1,"requires":{"objects":["base"]}}"#;
    fs::write(&scenario, original).unwrap();
    let v = run(
        &[
            "agent",
            "verify",
            "--project",
            project.to_str().unwrap(),
            "--map-ir",
            map.to_str().unwrap(),
            "--scenario",
            scenario.to_str().unwrap(),
            "--strict",
            "--ra3vm",
            "does-not-exist",
        ],
        false,
    );
    assert!(
        v["diagnostics"]
            .to_string()
            .contains("requires.objects: base")
    );
    assert_eq!(v["worldLoaded"], false);
    assert_eq!(v["scenarios"][0]["verification"], "unverified");
    assert_eq!(fs::read_to_string(&scenario).unwrap(), original);
}

#[test]
fn map_references() {
    let file = fixture(
        "map-refs",
        r#"import { scan } from "./scan";
WaypointModule.get_position(WaypointEnum.EnemyBase);
scan("ignored");
let unitName = "mutable";
UnitModule.from_name(unitName);
const choice = GetFrame() > 0 ? "a" : "b";
GetObjectByScriptName(choice);
print("ignored");"#,
    );
    fs::write(
        file.replace("main.ts", "scan.ts"),
        r#"export function scan(input: string): void {
    const id = "tank";
    AreaModule.is_unit_in_area(id, "zone");
    UnitHelper.get_unit_from_name(input);
}"#,
    )
    .unwrap();
    let result = run(
        &[
            "agent",
            "references",
            &file,
            "--context",
            "examples/context/context.json",
        ],
        true,
    );
    let refs = result["references"].as_array().unwrap();
    assert_eq!(refs.len(), 3, "{result}");
    assert_eq!(refs[0]["kind"], "object");
    assert_eq!(refs[0]["name"], "tank");
    assert!(refs[0]["file"].as_str().unwrap().ends_with("scan.ts"));
    assert_eq!(refs[0]["line"], 3);
    assert_eq!(refs[0]["column"], 32);
    assert_eq!(refs[1]["kind"], "area");
    assert_eq!(refs[1]["name"], "zone");
    assert_eq!(refs[2]["kind"], "waypoint");
    assert_eq!(refs[2]["name"], "敌军基地-1");
    assert_eq!(result["dynamic"].as_array().unwrap().len(), 3);
    assert!(
        result["dynamic"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["name"].is_null())
    );
    assert_eq!(
        run(&["capabilities"], true)["features"]["agentReferences"],
        true
    );
}
#[test]
fn metadata_search_and_recipe() {
    let d = run(&["describe", "EventSys.subscribe"], true);
    assert!(d["description"].is_string());
    assert!(d["recipes"].as_array().unwrap().contains(&json!("events")));
    let s = run(&["agent", "search", "监听"], true);
    assert!(
        s["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["name"] == "EventSys.subscribe")
    );
    assert!(
        s["recipes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["id"] == "events")
    );
    let r = run(&["recipe", "show", "events"], true);
    assert!(std::path::Path::new(r["example"].as_str().unwrap()).is_file());
    assert_eq!(run(&["agent", "explain", "L101"], true)["code"], "L101");
}
#[test]
fn calls_and_guards() {
    let file = fixture(
        "effects",
        "function pay(): void {\n MoneyModule.add_player_money(PlayerEnum.Player_1, 5);\n}\nframe { pay(); EventSys.process_frame(); }",
    );
    let v = run(&["lint", &file, "--strict"], false);
    assert_eq!(v["diagnostics"][0]["line"], 2);
    assert_eq!(v["diagnostics"][0]["code"], "L103");
    assert_eq!(v["diagnostics"][1]["code"], "L102");
    assert!(v["diagnostics"][0]["suggestion"].is_string());
    let safe_file = fixture(
        "guard",
        "frame { if (GetFrame() === 1) { MoneyModule.add_player_money(PlayerEnum.Player_1, 5); } }",
    );
    assert_eq!(
        run(&["lint", &safe_file, "--strict"], true)["diagnostics"],
        json!([])
    );
}
#[test]
fn resource_completeness() {
    let file = fixture(
        "resource",
        r#"const key = "COUNTER:score"; CounterModule.show_counter("score",key);"#,
    );
    let path = std::path::Path::new(&file).with_file_name("resources.json");
    let write = |complete: Value| {
        fs::write(&path,json!({"schemaVersion":1,"completeKinds":complete,"resources":[{"kind":"textures","id":"COUNTER:score","displayName":"图标"}]}).to_string()).unwrap()
    };
    write(json!([]));
    let v = run(&["resource", "validate", &file], true);
    assert_eq!(v["diagnostics"][0]["code"], "RES103");
    write(json!(["strings"]));
    let v = run(&["resource", "validate", &file], false);
    assert_eq!(v["diagnostics"][0]["code"], "RES101");
    let v = run(
        &[
            "resource",
            "search",
            "textures",
            "图标",
            "--resources",
            path.to_str().unwrap(),
        ],
        true,
    );
    assert_eq!(v["items"][0]["id"], "COUNTER:score");
    write(json!(["bad"]));
    assert_eq!(
        run(&["agent", "validate", &file], false)["diagnostics"][0]["code"],
        "RES001"
    );
}
#[test]
fn event_context() {
    let path = fixture(
        "events",
        r#"function repeatEvent(event: MapEvent): void {
        EventSys.emit("wave", nil, nil);
    }
    EventSys.subscribe("wave", repeatEvent);
    EventSys.subscribe(EventSys_EventType.TOP_BUTTON_CLICK, repeatEvent);"#,
    );
    let v = run(&["lint", &path], true);
    assert_eq!(v["diagnostics"][0]["code"], "L108");
    assert_eq!(v["diagnostics"][1]["code"], "L107");
    assert_eq!(
        run(
            &["lint", "examples/recipes/top-button.ts", "--strict"],
            true
        )["diagnostics"],
        json!([])
    );
}
#[test]
fn stages_are_independent() {
    let v = run(
        &["agent", "validate", "examples/events.ts", "--frames", "5"],
        true,
    );
    assert_eq!(v["stages"]["runtime"], "unverified");
    assert_eq!(v["stages"]["simulation"], "passed");
    assert_eq!(v["stages"]["proof"], "not_applicable");
    assert_eq!(v["build"]["mode"], "memory");
    let file = fixture("failed", "frame { assert(false); }");
    let v = run(&["agent", "validate", &file], false);
    assert_eq!(v["stages"]["simulation"], "failed");
    assert_eq!(v["stages"]["build"], "passed");
    let bad = fixture("broken", "let a: number = true;");
    let v = run(&["agent", "validate", &bad], false);
    assert_eq!(v["stages"]["check"], "failed");
    assert_eq!(v["stages"]["build"], "skipped");
    assert_eq!(v["diagnostics"][0]["line"], 1);
}
#[test]
fn project_catalog() {
    let v = run(
        &[
            "agent",
            "inspect",
            "--project",
            "examples/context/ra3ts.json",
        ],
        true,
    );
    assert_eq!(v["stages"]["resources"], "passed");
    assert_eq!(v["context"]["context"]["snapshot"]["mapId"], "demo");
    assert!(
        v["references"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["value"] == "Mod_Tank")
    );
}
#[test]
fn external_requires_explicit_pair() {
    let v = run(
        &[
            "agent",
            "validate",
            "examples/events.ts",
            "--scenario",
            "absent.json",
        ],
        false,
    );
    assert_eq!(v["diagnostics"][0]["code"], "AG003");
    let v = run(
        &[
            "agent",
            "validate",
            "examples/events.ts",
            "--scenario",
            "absent.json",
            "--ra3vm",
            "absent.exe",
        ],
        false,
    );
    assert_eq!(v["stages"]["simulation"], "failed");
    assert_eq!(v["stages"]["runtime"], "unverified");
}

#[test]
#[ignore = "Explicitly set RA3VM_ROOT to a trusted checkout with a debug executable and Lua 4"]
fn external_acceptance() {
    let root = std::env::var("RA3VM_ROOT").unwrap();
    let exe = format!("{root}/target/debug/ra3vm{}", std::env::consts::EXE_SUFFIX);
    for (scenario, ok) in [
        ("examples/acceptance.json", true),
        ("tests/fail.json", false),
    ] {
        let v = run(
            &[
                "agent",
                "validate",
                &format!("{root}/examples/acceptance.ts"),
                "--ra3vm",
                &exe,
                "--scenario",
                &format!("{root}/{scenario}"),
            ],
            ok,
        );
        assert_eq!(v["simulation"]["exitCode"], if ok { 0 } else { 1 });
        assert_eq!(v["stages"]["runtime"], "unverified");
        if !ok {
            assert!(
                v["diagnostics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["code"] == "VM_LUA" && d["line"].is_number())
            );
        }
    }
}

#[test]
fn verify_requires_project_and_scenarios() {
    for args in [
        [
            "agent",
            "verify",
            "--project",
            "examples/context/ra3ts.json",
        ],
        ["agent", "verify", "--scenario", "examples/vm/scenario.json"],
    ] {
        let v = run(&args, false);
        assert_eq!(v["diagnostics"][0]["code"], "AG001");
        assert_eq!(v["stages"]["simulation"], "skipped");
    }
    let v = run(
        &[
            "agent",
            "verify",
            "--project",
            "examples/context/ra3ts.json",
            "--scenario",
            "a",
            "--scenario",
            "b",
            "--ra3vm",
            "absent.exe",
            "--strict",
        ],
        false,
    );
    assert_eq!(v["stages"]["build"], "passed");
    assert_eq!(v["simulation"]["total"], 2);
    assert_eq!(v["scenarios"][1]["scenario"], "b");
    assert_eq!(v["stages"]["simulation"], "failed");
}

#[test]
#[ignore = "Set RA3VM_EXE to a trusted local VM"]
fn verify_suite() {
    let exe = std::env::var("RA3VM_EXE").unwrap();
    let main = fixture("suite", include_str!("../examples/vm/main.ts"));
    let dir = std::path::Path::new(&main).parent().unwrap();
    let project = dir.join("ra3ts.json");
    fs::write(
        &project,
        r#"{"schemaVersion":1,"entry":"main.ts","outDir":"dist"}"#,
    )
    .unwrap();
    let empty = dir.join("empty.json");
    fs::write(&empty, r#"{"frames":3,"assertions":[]}"#).unwrap();
    let bad = dir.join("bad.json");
    fs::write(
        &bad,
        include_str!("../examples/vm/scenario.json").replace("525", "526"),
    )
    .unwrap();
    let good = "examples/vm/scenario.json";
    let check = |first: &str, ok| {
        run(
            &[
                "agent",
                "verify",
                "--project",
                project.to_str().unwrap(),
                "--ra3vm",
                &exe,
                "--scenario",
                first,
                "--scenario",
                good,
                "--strict",
            ],
            ok,
        )
    };
    let v = check(good, true);
    assert_eq!(
        v["simulation"]["assertions"],
        json!({"requested":6,"passed":6})
    );
    assert_eq!(v["simulation"]["coverage"]["unknown"], json!([]));
    assert_eq!(v["simulation"]["coverage"]["dynamic"], json!([]));
    let v = check(empty.to_str().unwrap(), false);
    assert!(
        v["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "AG005" && d["scenarioIndex"] == 0)
    );
    assert_eq!(v["simulation"]["passed"], 1);
    let v = check(bad.to_str().unwrap(), false);
    assert_eq!(v["scenarios"][0]["status"], "failed");
    assert_eq!(v["scenarios"][1]["status"], "passed");
    assert!(!dir.join("dist").exists());
}
