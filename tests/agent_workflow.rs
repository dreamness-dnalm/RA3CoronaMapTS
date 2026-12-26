use serde_json::Value;
use std::{fs, path::Path, process::Command};

fn cli(dir: &Path, args: &[&str], ok: bool) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_ra3ts"))
        .current_dir(dir)
        .args(args)
        .arg("--json")
        .output()
        .unwrap();
    assert_eq!(out.status.success(), ok, "{args:?} {out:?}");
    serde_json::from_slice(if ok { &out.stdout } else { &out.stderr }).unwrap()
}

#[test]
fn discovery_and_summary() {
    let root = std::env::temp_dir().join(format!(
        "ra3ts-workflow-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let run = |args: &[&str]| cli(&root, args, true);
    let features = &run(&["capabilities"])["features"];
    assert_eq!(features["agentWorkflow"], true);
    assert_eq!(features["agentSummary"], true);
    let empty = run(&["agent", "summary"]);
    assert_eq!(empty["entry"], "unknown");
    assert_eq!(empty["snapshot"]["dirty"], "unknown");
    assert_eq!(empty["validation"], "unverified");
    assert_eq!(empty["runtime"], "unverified");
    let project = root.join("ra3ts.json");
    fs::write(&project, "{").unwrap();
    let list = run(&["agent", "workflow", "list"]);
    let map_policy = list["mapPolicy"].as_str().unwrap();
    assert!(map_policy.contains("至少有 2 个不同玩家的有效出生点"));
    let policy = list["gameplayPolicy"].as_str().unwrap();
    for rule in ["只用 ra3ts", "禁止用原生脚本或手写 Lua 回退或混写", "报告阻塞", "只读检查", "编辑地图对象", "编译器生成 Lua"] {
        assert!(policy.contains(rule), "{rule}");
    }
    for id in [
        "enter",
        "modify",
        "debug",
        "preflight",
        "verify",
        "recover",
        "deliver",
    ] {
        assert!(
            list["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v["id"] == id && v.get("commands").is_none())
        );
        let detail = run(&["agent", "workflow", "show", id]);
        assert_eq!(detail["mapPolicy"], map_policy);
        assert_eq!(detail["gameplayPolicy"], policy);
        assert_eq!(detail["id"], id);
        assert!(!detail["commands"].as_array().unwrap().is_empty());
        if let Some(ids) = detail["recipes"].as_array() {
            for recipe in ids {
                assert_eq!(
                    run(&["recipe", "show", recipe.as_str().unwrap()])["id"],
                    *recipe
                );
            }
        }
    }
    assert_eq!(
        cli(&root, &["agent", "workflow", "show", "missing"], false)["code"],
        "AG002"
    );
    fs::write(
        &project,
        r#"{"schemaVersion":1,"entry":"main.ts","outDir":"dist","context":"context.json"}"#,
    )
    .unwrap();
    fs::write(root.join("main.ts"), "frame {}").unwrap();
    fs::write(
        root.join("context.json"),
        r#"{"schemaVersion":1,"snapshot":{"mapId":"north","revision":1,"dirty":false}}"#,
    )
    .unwrap();
    let full = run(&["agent", "context", "--project", "ra3ts.json"]);
    let brief = run(&["agent", "summary", "--project", "ra3ts.json"]);
    assert!(full["project"].is_object() && brief.get("project").is_none());
    assert_eq!(brief["entry"], full["entry"]);
    assert_eq!(brief["snapshot"]["dirty"], false);
    assert_eq!(brief["snapshot"]["sha256"], full["context"]["sha256"]);
    assert_eq!(brief["manifest"]["exists"], false);
    assert_eq!(brief["manifest"]["current"], "unchecked");
    for (family, op) in [("agent", "references"), ("resource", "validate")] {
        run(&[
            family,
            op,
            "--project",
            "ra3ts.json",
            "--context",
            "context.json",
        ]);
    }
    assert!(brief.to_string().len() < full.to_string().len());
    assert!(!root.join("dist").exists());
    fs::remove_dir_all(root).unwrap();
}
