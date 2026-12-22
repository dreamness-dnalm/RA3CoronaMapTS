use corona::context::{CompilerSession, ProjectContext};
use serde_json::{Value, json};
use std::process::Command;
fn data() -> Value {
    serde_json::from_str(include_str!("../examples/context/context.json")).unwrap()
}
fn session(v: Value) -> CompilerSession {
    CompilerSession::new(ProjectContext::from_json(v).unwrap())
}
#[test]
fn snapshots_are_isolated_and_escaped() {
    let mut v = data();
    v["waypoints"]["items"][0]["value"] = json!("a\"\\\n中");
    let src = "print(WaypointEnum.EnemyBase);";
    let a = session(v).compile(src).unwrap();
    assert!(
        a.init.contains(r#""a\034\092\010\228\184\173""#),
        "{}",
        a.init
    );
    assert!(!a.init.contains("WaypointEnum"));
    assert_ne!(a.init, session(data()).compile(src).unwrap().init);
    assert!(corona::compile(src).is_err());
}
#[test]
fn complete_partial_missing() {
    let mut v = data();
    let s = session(v.clone());
    let err = s.compile("print(WaypointEnum.EnmyBase);").unwrap_err();
    assert_eq!(err["suggestions"][0], "EnemyBase");
    assert_eq!(err["column"], 20);
    assert!(s.compile("print(WaypointEnum.Player_1_Start);").is_err());
    assert!(s.compile("print(ThingEnum.SovietMiner);").is_ok());
    assert_eq!(
        s.compile(r#"print(TeamEnum["EnemyMain"]);"#).unwrap_err()["code"],
        "CTX104"
    );
    v["players"]["items"] = json!([]);
    assert!(ProjectContext::from_json(v.clone()).is_err());
    v.as_object_mut().unwrap().remove("players");
    assert!(session(v).compile("print(PlayerEnum.Player_1);").is_ok());
}
#[test]
fn validate_and_check_strings() {
    let mut v = data();
    v["things"]["items"]
        .as_array_mut()
        .unwrap()
        .push(data()["things"]["items"][0].clone());
    assert!(ProjectContext::from_json(v).is_err());
    let s = session(data());
    assert_eq!(
        s.compile(r#"const wp: WaypointEnum = "Missing";"#)
            .unwrap_err()["code"],
        "CTX102"
    );
    let p = s.compile(r#"UIModule.show_unit_intro("Other");"#).unwrap();
    assert_eq!(p.warnings[0]["code"], "CTX102");
    let err=s.compile(r#"UnitCreateHelper.create_unit_at_waypoint("u","Mod_Tank",TeamEnum.EnemyMain,"Missing");"#).unwrap_err();
    assert_eq!(err["resourceKind"], "waypoints");
    assert!(
        s.compile(include_str!("../examples/context/main.ts"))
            .unwrap()
            .warnings
            .is_empty()
    );
}
#[test]
fn explicit_build_paths_with_partial_project_config() {
    let dir = std::env::temp_dir().join(format!(
        "ra3ts-context-cli-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    std::fs::copy("examples/context/context.json", dir.join("context.json")).unwrap();
    std::fs::copy("examples/context/main.ts", dir.join("main.ts")).unwrap();
    std::fs::write(
        dir.join("ra3ts.json"),
        r#"{"schemaVersion":1,"validation":{"things":"warning"}}"#,
    )
    .unwrap();
    let config = dir.join("ra3ts.json");
    let context = dir.join("context.json");
    let entry = dir.join("main.ts");
    let out = dir.join("dist");
    let run = |check: bool| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ra3ts"));
        command
            .args([
                "--project",
                config.to_str().unwrap(),
                "--context",
                context.to_str().unwrap(),
                "build",
                entry.to_str().unwrap(),
                out.to_str().unwrap(),
            ])
            .current_dir(&dir);
        if check {
            command.arg("--check-build");
        }
        command.output().unwrap()
    };
    let built = run(false);
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    assert!(out.join("manifest.json").is_file() && out.join("build-info.json").is_file());
    let checked = run(true);
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
    let report: Value = serde_json::from_slice(&checked.stdout).unwrap();
    assert_eq!(report["ok"], true);
    assert_eq!(report["current"], true);
    let info: Value =
        serde_json::from_slice(&std::fs::read(out.join("build-info.json")).unwrap()).unwrap();
    assert_eq!(report["manifestSha256"], info["manifestSha256"]);
    assert_eq!(report["context"], info["context"]);
    std::fs::write(out.join("main/init.lua"), "changed").unwrap();
    let stale = run(true);
    assert!(!stale.status.success());
    let error: Value = serde_json::from_slice(&stale.stderr).unwrap();
    assert_eq!(error["code"], "E347");
    assert_eq!(error["checkBuild"], true);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn cli_project_and_queries() {
    for args in [
        vec!["check"],
        vec!["context", "validate"],
        vec!["context", "search", "things", "坦克"],
        vec!["context", "describe", "players", "Enemy"],
    ] {
        let o = Command::new(env!("CARGO_BIN_EXE_ra3ts"))
            .current_dir("examples/context")
            .args(&args)
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "{:?}",
            String::from_utf8_lossy(&o.stderr)
        );
        let v: Value = serde_json::from_slice(&o.stdout).unwrap();
        if args.contains(&"search") {
            assert_eq!(v["items"][0]["value"], "Mod_Tank");
        }
    }
}
