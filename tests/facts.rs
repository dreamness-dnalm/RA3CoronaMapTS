use corona::context::{CompilerSession, ProjectContext};
use serde_json::{Value, json};
use std::{fs, process::Command};
fn data() -> Value {
    serde_json::from_str(include_str!("../examples/context/context.json")).unwrap()
}
fn session(v: Value) -> CompilerSession {
    CompilerSession::new(ProjectContext::from_json(v).unwrap())
}
#[test]
fn unknown_is_not_false() {
    let s = session(data());
    for src in [
        r#"print(MapFacts.hasThing("unknown"));"#,
        "print(MapFacts.thingCount);",
        "print(MapFacts.hasTeam(x));",
    ] {
        assert_eq!(s.compile(src).unwrap_err()["code"], "CTX201");
    }
    assert_eq!(
        corona::compile("print(MapFacts.playerCount);").unwrap_err()["code"],
        "CTX201"
    );
    let p=s.compile(r#"print(MapFacts.hasThing("Mod_Tank"), MapFacts.hasWaypoint("missing"),MapFacts.namedUnitCount,MapFacts.initialUnitType("guard01","Mod_Tank"));"#).unwrap();
    assert!(p.init.contains("print(true, false, 1, true)"), "{}", p.init);
}
#[test]
fn invalid_relationships() {
    for ids in [json!(["missing"]), json!(["waypoints-1", "waypoints-1"])] {
        let mut d = data();
        d["waypointGroups"]["items"][0]["waypointIds"] = ids;
        assert!(ProjectContext::from_json(d).is_err());
    }
    let mut d = data();
    d["namedUnits"]["items"][0]["initialTeamId"] = json!("missing");
    assert!(ProjectContext::from_json(d).is_err());
}
#[test]
fn facts_drive_solver_and_reject_vacuous_proofs() {
    let source =
        "prove capacity(n:int) requires n >= 0 && n < MapFacts.waypointCount; { return n === 0; }";
    let p = session(data()).compile(source).unwrap();
    assert_eq!(p.checks[0]["engine"], "z3");
    let mut d = data();
    d["waypoints"]["items"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"2","value":"Other","symbol":"Other"}));
    assert_eq!(
        session(d.clone()).compile(source).unwrap_err()["code"],
        "E303"
    );
    d["waypoints"]["items"] = json!([]);
    d["waypointGroups"]["items"][0]["waypointIds"] = json!([]);
    assert_eq!(
        session(d.clone()).compile(source).unwrap_err()["code"],
        "E311"
    );
    assert!(
        session(d)
            .compile(include_str!("../examples/context/main.ts"))
            .is_err()
    );
}
#[test]
fn baseline_and_build_freshness() {
    let dir = std::env::temp_dir().join(format!(
        "ra3ts-facts-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    for f in ["context.json", "ra3ts.json", "main.ts"] {
        fs::copy(format!("examples/context/{f}"), dir.join(f)).unwrap();
    }
    let run = |args: &str, ok: bool| {
        let o = Command::new(env!("CARGO_BIN_EXE_ra3ts"))
            .current_dir(&dir)
            .args(args.split_whitespace())
            .output()
            .unwrap();
        assert_eq!(
            o.status.success(),
            ok,
            "{args} {}",
            String::from_utf8_lossy(&o.stderr)
        );
        if o.stdout.is_empty() {
            String::from_utf8_lossy(&o.stderr)
                .lines()
                .rev()
                .find_map(|line| serde_json::from_str::<Value>(line).ok())
                .unwrap_or(Value::Null)
        } else {
            serde_json::from_slice(&o.stdout).unwrap()
        }
    };
    run("prove --baseline", true);
    run("prove --locked", true);
    run("build", true);
    let info = dir.join("dist/build-info.json");
    let built = run("build --check-build", true);
    assert_eq!(built["current"], true);
    let built_info: Value = serde_json::from_slice(&fs::read(&info).unwrap()).unwrap();
    assert_eq!(built["manifestSha256"], built_info["manifestSha256"]);
    assert_eq!(built["context"], built_info["context"]);
    let old = fs::read(&info).unwrap();
    let mut d = data();
    d["resourceFacts"] = json!({"environmentHash":"a","things":{"Mod_Tank":true}});
    fs::write(dir.join("context.json"), d.to_string()).unwrap();
    assert_eq!(run("prove --locked", false)["code"], "E344");
    assert_eq!(run("build --check-build", false)["code"], "E347");
    d["areas"]["items"][0]["displayName"] = json!("changed");
    fs::write(dir.join("context.json"), d.to_string()).unwrap();
    assert_eq!(run("prove --diff", true)["contextChanged"], true);
    assert_eq!(run("prove --locked", false)["code"], "E344");
    let stale = run("build --check-build", false);
    assert_eq!(stale["code"], "E347");
    assert_eq!(stale["checkBuild"], true);
    assert_eq!(old, fs::read(&info).unwrap());
    let manifest = fs::read(dir.join("dist/manifest.json")).unwrap();
    assert!(!manifest.is_empty());
    run("prove --baseline --update", true);
    run("prove --locked", true);
    assert_eq!(
        run("prove --history", true)["history"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    run("build", true);
    d["resourceFacts"]["environmentHash"] = json!("b");
    fs::write(dir.join("context.json"), d.to_string()).unwrap();
    assert_eq!(run("prove --locked", false)["code"], "E344");
    assert_eq!(run("build --check-build", false)["code"], "E347");
    d["resourceFacts"]["environmentHash"] = json!("a");
    fs::write(dir.join("context.json"), d.to_string()).unwrap();
    fs::write(dir.join("dist/main/init.lua"), "changed").unwrap();
    let tampered = run("build --check-build", false);
    assert_eq!(tampered["code"], "E347");
    assert!(tampered["path"].as_str().unwrap().ends_with("main/init.lua"));
    fs::remove_file(dir.join("dist/main/init.lua")).unwrap();
    let missing = run("build --check-build", false);
    assert_eq!(missing["code"], "E347");
    assert!(missing["message"].as_str().unwrap().contains("缺失"));
    run("build", true);
    fs::remove_file(dir.join("dist/build-info.json")).unwrap();
    assert_eq!(run("build --check-build", false)["code"], "E347");
    run("build", true);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn relation_facts() {
    let mut d = data();
    let check = r#"prove ownership(){return MapFacts.initialUnitOwnedBy("guard01","Player_2") && MapFacts.waypointInGroup("敌军基地-1","spawns");}"#;
    session(d.clone()).compile(check).unwrap();
    d["namedUnits"]["items"][0]
        .as_object_mut()
        .unwrap()
        .remove("initialTeamId");
    assert_eq!(session(d).compile(check).unwrap_err()["code"], "CTX201");
}
