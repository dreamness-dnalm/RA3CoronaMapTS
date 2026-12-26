use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

struct Fixture(PathBuf);
impl Fixture {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ra3ts-debug-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ra3ts"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }
    fn ok(&self, args: &[&str]) -> Vec<u8> {
        let out = self.cli(args);
        assert!(
            out.status.success(),
            "{args:?} {}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.stdout
    }
    fn json(&self, path: &str) -> Value {
        serde_json::from_slice(&fs::read(self.0.join(path)).unwrap()).unwrap()
    }
    fn replay(&self, frames: usize) -> String {
        let result = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "replay_emitted_lua", "--nocapture"])
            .env("RA3TS_TEST_REPLAY", &self.0)
            .env("RA3TS_TEST_FRAMES", frames.to_string())
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        String::from_utf8(result.stdout)
            .unwrap()
            .lines()
            .filter(|s| s.starts_with("[RA3TS]"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

// Capture the real C Lua 4 VM's stdout via a child test process.
#[test]
fn replay_emitted_lua() {
    let Some(dir) = std::env::var_os("RA3TS_TEST_REPLAY") else {
        let d = Fixture::new("no-calls");
        fs::write(d.0.join("main.ts"), "assert(true);").unwrap();
        d.ok(&["build", "main.ts", "debug", "--debug"]);
        assert_eq!(d.json("debug/build-info.json")["debug"]["sites"], 0);
        assert!(d.replay(1).is_empty());
        return;
    };
    let root = Path::new(&dir);
    let mut p = corona::compile_file(root.join("main.ts")).unwrap();
    for (name, code) in [("init.lua", &mut p.init), ("frame.lua", &mut p.frame)] {
        if !code.is_empty() {
            *code = fs::read_to_string(root.join("debug/main").join(name)).unwrap();
        }
    }
    corona::run_program(
        &p,
        std::env::var("RA3TS_TEST_FRAMES").unwrap().parse().unwrap(),
    )
    .unwrap();
}

#[test]
fn offline_export_and_observations() {
    use serde_json::json;
    let d = Fixture::new("offline");
    fs::write(d.0.join("main.ts"), include_str!("../examples/events.ts")).unwrap();
    d.ok(&["build", "main.ts", "debug", "--debug"]);
    let mut info = d.json("debug/build-info.json");
    let id = &info["debug"]["buildId"];
    assert_eq!(&d.json("debug/source-map.json")["buildId"], id);
    let file = d.0.join("export.json");
    let save = |lines: Value| {
        fs::write(
            &file,
            format!(
                "\u{feff}{:#}",
                json!({"ok":true,"message":"lua logs","lines":lines})
            ),
        )
        .unwrap()
    };
    let line = |frame: Value| {
        format!(
            "[Lua] [RA3TS] {}",
            json!({"frame":frame,"kind":"test","data":{"x":1},"buildId":id})
        )
    };
    let args = ["diagnose", "debug", "export.json", "--observations"];
    save(json!([
        "Team not found",
        line(json!(0)),
        line(json!("2")),
        line(Value::Null),
        line(json!(1.5)),
        line(json!(3))
    ]));
    let report: Value = serde_json::from_slice(&d.ok(&args[..3])).unwrap();
    assert_eq!(report["buildMatch"], "matched");
    assert_eq!(report["events"][0]["logLine"], 2);
    assert_eq!(
        report["diagnostics"][0]["evidence"]["buildMatch"],
        "unverified"
    );
    let samples: Value = serde_json::from_slice(&d.ok(&args)).unwrap();
    assert_eq!(
        samples,
        json!([{"frame":0,"kind":"test","data":{"x":1}},{"frame":3,"kind":"test","data":{"x":1}}])
    );
    for (extra, state) in [
        ("[RA3TS] {}", "unverified"),
        ("[RA3TS] {broken", "unverified"),
        (r#"[RA3TS] {"buildId":"other"}"#, "mismatch"),
    ] {
        save(json!([extra, line(json!(1))]));
        let report: Value = serde_json::from_slice(&d.ok(&args[..3])).unwrap();
        assert_eq!(report["buildMatch"], state);
        assert!(!d.cli(&args).status.success());
    }
    save(json!([123]));
    assert!(!d.cli(&args[..3]).status.success());
    save(json!([line(json!(1))]));
    let report: Value = serde_json::from_slice(&d.ok(&["diagnose", "export.json"])).unwrap();
    assert_eq!(report["buildMatch"], "unverified");
    info["debug"]["buildId"] = json!("changed");
    fs::write(d.0.join("debug/build-info.json"), info.to_string()).unwrap();
    assert!(!d.cli(&args[..3]).status.success());
}

#[test]
fn incomplete_init_reports_last_entry_without_overwriting_first_error() {
    let d = Fixture::new("init");
    fs::write(d.0.join("main.ts"), "let x = 1;\nframe { x = x + 1; }").unwrap();
    d.ok(&["build", "main.ts", "debug", "--debug"]);
    let map = d.json("debug/source-map.json");
    let frame = fs::read_to_string(d.0.join("debug/main/frame.lua")).unwrap();
    let plain = corona::compile_file(d.0.join("main.ts")).unwrap();
    assert_eq!(frame.lines().count(), plain.frame.lines().count());
    for line in plain
        .frame
        .lines()
        .enumerate()
        .filter(|(_, s)| s.contains("RA3TS_INIT_INCOMPLETE"))
    {
        assert!(
            frame
                .lines()
                .nth(line.0)
                .unwrap()
                .contains(map["buildId"].as_str().unwrap())
        );
    }
    let site = &map["locations"][0]["luaLine"];
    assert!(site.as_u64().unwrap() > 0);
    let first = "attempt to call global 'foo' (a nil value)";
    let mut log = first.to_owned();
    for (state, id, line) in [
        (1, &map["buildId"], site),
        (0, &map["buildId"], &serde_json::json!(0)),
        (0, &map["buildId"], site),
        (1, &Value::Null, site),
        (1, &serde_json::json!("old"), site),
    ] {
        let mut record = serde_json::json!({"kind":"init","name":"RA3TS_INIT_INCOMPLETE",
            "state":state,"lua":"init.lua","luaLine":line});
        if !id.is_null() {
            record["buildId"] = id.clone();
        }
        log.push_str(&format!("\n[RA3TS] {record}"));
    }
    fs::write(d.0.join("game.log"), log).unwrap();
    let report: Value = serde_json::from_slice(&d.ok(&["diagnose", "debug", "game.log"])).unwrap();
    let diag = &report["diagnostics"];
    assert_eq!(diag[0]["evidence"]["raw"], first);
    assert_eq!(diag[1]["code"], "RA3TS_INIT_INCOMPLETE");
    assert_eq!(diag[1]["evidence"]["lastEntered"]["luaLine"], *site);
    assert!(diag[1].get("line").is_none());
    assert!(diag[1]["hypothesis"].is_null());
    assert_eq!(diag.as_array().unwrap().len(), 6);
    for i in 1..5 {
        assert!(report["events"][i]["source"].is_null());
        assert!(diag[i + 1]["evidence"]["lastEntered"].is_null());
    }
}

#[test]
fn debug_build_and_diagnosis() {
    let d = Fixture::new("events");
    fs::write(d.0.join("main.ts"), include_str!("../examples/events.ts")).unwrap();
    d.ok(&["build", "main.ts", "plain"]);
    d.ok(&["build", "main.ts", "debug", "--debug"]);
    d.ok(&["build", "main.ts", "debug", "--debug", "--check-build"]);
    assert!(
        !d.cli(&["build", "main.ts", "debug", "--check-build"])
            .status
            .success()
    );
    let plain = d.json("plain/source-map.json");
    let debug = d.json("debug/source-map.json");
    assert_eq!(plain["locations"], debug["locations"]);
    assert_eq!(d.json("plain/manifest.json"), d.json("debug/manifest.json"));
    let p = corona::compile_file(d.0.join("main.ts")).unwrap();
    for (name, code) in [("init.lua", p.init), ("frame.lua", p.frame)] {
        assert_eq!(
            fs::read_to_string(d.0.join("plain/main").join(name)).unwrap(),
            code
        );
        let emitted = fs::read(d.0.join("debug/main").join(name)).unwrap();
        assert_eq!(debug["scripts"][name], corona::digest(&emitted));
    }
    assert!(d.json("plain/build-info.json").get("debug").is_none());
    let log = d.replay(5);
    assert_eq!(log.lines().count(), 5, "{log}");
    let lines: Vec<Value> = log
        .lines()
        .map(|s| serde_json::from_str(s.strip_prefix("[RA3TS] ").unwrap()).unwrap())
        .collect();
    assert_eq!(lines[0]["name"], "EventSys.subscribe");
    assert_eq!(lines[0]["data"]["literal"], "wave");
    assert_eq!(lines[2]["frame"], 1);
    assert_eq!(lines[3]["frame"], 2);
    let pos = lines[0]["luaLine"].as_u64().unwrap();
    let sample = format!(
        "{log}\nTeam not found init.lua:{pos}\nUnexpected NULL player\nattempt to call global 'foo' (a nil value)\n[RA3TS] {{broken\n[RA3TS] {{\"lua\":\"init.lua\",\"luaLine\":{pos},\"buildId\":\"other\"}}\nnoise"
    );
    fs::write(d.0.join("game.log"), sample).unwrap();
    let report: Value =
        serde_json::from_slice(&d.ok(&["diagnose", "debug", "game.log", "--json"])).unwrap();
    assert_eq!(report["ignored"], 1);
    assert_eq!(report["events"][0]["source"]["luaLine"], pos);
    assert_eq!(report["events"][5]["source"], Value::Null);
    let diag = &report["diagnostics"];
    assert_eq!(diag[0]["line"], report["events"][0]["source"]["line"]);
    assert!(diag[0]["hypothesis"].is_string());
    assert!(diag[1].get("line").is_none());
    for (i, code) in ["DBG101", "DBG102", "DBG103", "DBG001", "DBG002"]
        .iter()
        .enumerate()
    {
        assert_eq!(diag[i]["code"], *code);
    }
    let standalone: Value = serde_json::from_slice(&d.ok(&["diagnose", "game.log"])).unwrap();
    assert_eq!(standalone["events"][0]["source"], Value::Null);
    let mismatch: Value =
        serde_json::from_slice(&d.ok(&["diagnose", "plain", "game.log"])).unwrap();
    assert_eq!(mismatch["events"][0]["source"], Value::Null);
    assert_eq!(mismatch["diagnostics"][0]["code"], "DBG002");
    fs::write(d.0.join("debug/main/init.lua"), "changed").unwrap();
    let out = d.cli(&["diagnose", "debug", "game.log"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("E349"));
}

#[test]
fn imported_module_source_and_no_phantom_calls() {
    let d = Fixture::new("module");
    fs::write(
        d.0.join("main.ts"),
        r#"import { pay } from "./rules";
print("EventSys.emit(ignored)");
if (GetFrame() === 0) { pay(); }
assert(MoneyModule.get_player_money(PlayerEnum.Player_1) === 42);"#,
    )
    .unwrap();
    fs::write(
        d.0.join("rules.ts"),
        "export function pay(): void {\nMoneyModule.add_player_money(PlayerEnum.Player_1, 42);\n}",
    )
    .unwrap();
    d.ok(&["build", "main.ts", "debug", "--debug", "--full-stdlib"]);
    let log = d.replay(0);
    assert_eq!(log.lines().count(), 1);
    let wrapped = serde_json::json!({"kind":"print","frame":0,"data":log});
    fs::write(
        d.0.join("game.log"),
        format!("[engine] {log}\n[RA3TS]{wrapped}"),
    )
    .unwrap();
    let report: Value = serde_json::from_slice(&d.ok(&["diagnose", "debug", "game.log"])).unwrap();
    let source = &report["events"][0]["source"];
    assert_eq!(source, &report["events"][1]["source"]);
    assert_eq!(source["line"], 2);
    assert!(source["file"].as_str().unwrap().ends_with("rules.ts"));
    let wrong = log.replace("buildId\":\"", "buildId\":\"old-");
    let rows = serde_json::json!([
        {"kind":"action","data":log}, wrapped,
        {"kind":"print","frame":0,"data":wrong},
        {"kind":"print","frame":0,"data":"[RA3TS] {\"lua\":\"init.lua\",\"luaLine\":1}"}
    ]);
    for trace in [
        rows.clone(),
        serde_json::json!({"rows":rows}),
        serde_json::json!({"jsonrpc":"2.0","id":1,"result":{"rows":rows}}),
    ] {
        fs::write(d.0.join("trace.json"), trace.to_string()).unwrap();
        let result: Value =
            serde_json::from_slice(&d.ok(&["diagnose", "debug", "trace.json", "--json"])).unwrap();
        let events = result["events"].as_array().unwrap();
        assert_eq!(events.len(), 3);
        assert_eq!(events[0]["logLine"], 2);
        assert_eq!(events[0]["source"], *source);
        assert_eq!(events[1]["buildMatch"], "mismatch");
        assert_eq!(events[2]["buildMatch"], "unverified");
        assert!(events[1]["source"].is_null() && events[2]["source"].is_null());
    }
}

#[test]
fn limits_do_not_suppress_actions() {
    let d = Fixture::new("budget");
    let body = "MoneyModule.add_player_money(PlayerEnum.Player_1, 1);\n".repeat(10);
    fs::write(d.0.join("main.ts"),format!("frame {{\n{body}assert(MoneyModule.get_player_money(PlayerEnum.Player_1) === GetFrame() * 10);\n}}")).unwrap();
    d.ok(&["build", "main.ts", "debug", "--debug"]);
    let log = d.replay(66);
    assert_eq!(log.lines().count(), 512);
    let last: Value = serde_json::from_str(
        log.lines()
            .last()
            .unwrap()
            .strip_prefix("[RA3TS] ")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(last["frame"], 64);
    assert_eq!(last["kind"], "action");
}
