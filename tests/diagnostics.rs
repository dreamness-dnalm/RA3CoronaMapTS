use serde_json::{Value, json};
use std::{fs, path::PathBuf, process::Command};
fn work(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("ra3ts-{name}-{}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    path
}
fn cli(dir: &PathBuf, args: &[&str], ok: bool) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_ra3ts"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(out.status.success(), ok, "{:?}", out);
    let bytes = if ok { out.stdout } else { out.stderr };
    if bytes.is_empty() {
        return Value::Null;
    }
    serde_json::from_slice(&bytes).unwrap()
}

#[test]
fn effects_and_mapping() {
    let d = work("mapping");
    fs::write(
        d.join("lib.ts"),
        "export function tick(): void {\n  CounterModule.set_counter_value(\"score\", 1);\n}\n",
    )
    .unwrap();
    fs::write(
        d.join("main.ts"),
        "import { tick } from \"./lib\";\nframe {\n  tick();\n}\n",
    )
    .unwrap();
    cli(&d, &["build", "main.ts", "out"], true);
    let info: Value =
        serde_json::from_slice(&fs::read(d.join("out/build-info.json")).unwrap()).unwrap();
    let calls = &info["verification"]["apiCalls"];
    assert_eq!(calls[0]["effects"], json!(["writeState"]));
    assert_eq!(calls[0]["line"], 2);
    let lua = fs::read_to_string(d.join("out/main/init.lua")).unwrap();
    let n = lua
        .lines()
        .position(|l| l.contains("set_counter_value"))
        .unwrap()
        + 1;
    let frame = fs::read_to_string(d.join("out/main/frame.lua")).unwrap();
    let f = frame
        .lines()
        .position(|l| l.contains("cts_ra3ts_module0_tick"))
        .unwrap()
        + 1;
    let row = cli(&d, &["locate", "out", "init.lua", &n.to_string()], true);
    assert!(row["file"].as_str().unwrap().ends_with("lib.ts"));
    assert_eq!(row["line"], 2);
    assert_eq!(row["column"], 3);
    fs::write(
        d.join("game.log"),
        format!("  <file `main/init.lua': line {n}>\nframe.lua:{f}: error\nother_init.lua:1\nplain"),
    )
    .unwrap();
    let report = cli(&d, &["logs", "out", "game.log"], true);
    assert_eq!(report["mapped"], 2);
    assert_eq!(report["entries"][1]["source"]["line"], 3);
    assert_eq!(report["unmapped"], 2);
    fs::write(d.join("out/source-map.json"), "{}").unwrap();
    assert_eq!(cli(&d, &["logs", "out", "game.log"], false)["code"], "E349");
    assert_eq!(
        cli(&d, &["build", "main.ts", "out", "--check-build"], false)["code"],
        "E347"
    );
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn postcondition_gate() {
    let d = work("post");
    let src = d.join("main.ts");
    fs::write(&src, "function pay(n:int):int requires n>=0; {return n;}").unwrap();
    let c = cli(&d, &["coverage", "main.ts"], true);
    assert_eq!(c["requires"], 1);
    assert_eq!(c["ensures"], 0);
    cli(&d, &["build", "main.ts", "out", "--strict-proof"], true);
    assert_eq!(
        cli(&d, &["build", "main.ts", "out", "--strict-ensures"], false)["code"],
        "E348"
    );
    fs::write(
        &src,
        "function pay(n:int):int requires n>=0; ensures result==n; {return n;}",
    )
    .unwrap();
    cli(&d, &["build", "main.ts", "out", "--strict-ensures"], true);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn resource_branches() {
    let d = work("branches");
    fs::write(
        d.join("main.ts"),
        r#"function tank():string {return "Tank";}
UIModule.show_unit_intro(tank());
let flag=true; let other=false; let x = "dynamic";
UIModule.show_unit_intro(flag ? "A" : (other ? "B" : x));"#,
    )
    .unwrap();
    let report = cli(&d, &["dependencies", "main.ts"], true);
    assert_eq!(report["things"], json!(["A", "B", "Tank"]));
    assert_eq!(report["unresolved"].as_array().unwrap().len(), 1);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn runtime_and_static_calls() {
    let d = work("guarded");
    let decl = "function gate(x:boolean):boolean requires x; ensures result==x; {return x;}";
    fs::write(
        d.join("main.ts"),
        format!("{decl}\nlet v=true;\nprint(gate(v));"),
    )
    .unwrap();
    let report = cli(&d, &["check", "main.ts"], true);
    assert_eq!(report["runtimeChecks"][0]["line"], 3);
    fs::write(
        d.join("main.ts"),
        format!("{decl}\nprint(gate(!(1<2) || false));"),
    )
    .unwrap();
    assert_eq!(cli(&d, &["check", "main.ts"], false)["code"], "E313");
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn effect_catalog() {
    let mut seen = std::collections::BTreeSet::new();
    for line in include_str!("../stdlib/effects.txt").lines() {
        let (name, tag) = line.split_once(' ').unwrap();
        assert!(seen.insert(name));
        let v = corona::inspect::describe(name).unwrap();
        assert_eq!(v["items"][0]["effects"], json!([tag]), "{name}");
    }
    assert_eq!(
        corona::inspect::describe("ExecuteAction").unwrap()["items"][0]["effects"],
        json!(["unknown"])
    );
}
