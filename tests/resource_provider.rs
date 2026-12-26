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
fn dir(tag: &str) -> String {
    let d = format!("target/mod-test-{}-{}", std::process::id(), tag);
    fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn validate_uses_terminal_vm_identity() {
    // Standalone test process: the synthetic scenario supplies the terminal summary.
    let d = dir("identity");
    let stub = format!("{d}/fixture.rs");
    let exe = format!("{d}/fixture{}", std::env::consts::EXE_SUFFIX);
    fs::write(&stub,r##"
fn main(){
    let a:Vec<_>=std::env::args().collect();
    if a[1]=="support" {
        println!("{}", r#"{"schemaVersion":1,"actions":[],"conditions":[],"hostFunctions":[],"resourceProvider":{"protocolVersion":1}}"#);
    } else {
        assert_eq!(a[1],"simulate");
        println!("[RA3TS] {}",r#"{"kind":"info","resourceProvider":{"modFingerprint":"fixture","revision":"1"}}"#);
        println!("[RA3TS] {}",std::fs::read_to_string(&a[3]).unwrap());
    }
}
"##).unwrap();
    assert!(
        Command::new("rustc")
            .args([&stub, "-o", &exe])
            .status()
            .unwrap()
            .success()
    );
    let src = format!("{d}/main.ts");
    let case = format!("{d}/case.json");
    let snap = format!("{d}/used.json");
    fs::write(&src, "const n = 1;").unwrap();
    fs::write(
        &snap,
        json!({"schemaVersion":1,"modFingerprint":"fixture","revision":"1","items":[]}).to_string(),
    )
    .unwrap();
    let base = [
        "agent",
        "validate",
        &src,
        "--ra3vm",
        &exe,
        "--scenario",
        &case,
    ];
    for (identity, expected, strict, ok) in [
        (
            json!({"modFingerprint":"fixture","revision":"1"}),
            "verified",
            false,
            true,
        ),
        (
            json!({"modFingerprint":"other","revision":"1"}),
            "mismatch",
            false,
            false,
        ),
        (
            json!({"modFingerprint":"fixture","revision":"2"}),
            "mismatch",
            false,
            false,
        ),
        (json!({"revision":"2"}), "mismatch", false, false),
        (
            json!({"modFingerprint":"fixture","revision":1}),
            "unverified",
            false,
            true,
        ),
        (Value::Null, "unverified", false, true),
        (Value::Null, "unverified", true, false),
    ] {
        let mut summary =
            json!({"kind":"summary","passed":true,"frames":1,"frame":1,"assertions":0});
        if !identity.is_null() {
            summary["resourceProvider"] = identity;
        }
        fs::write(&case, summary.to_string()).unwrap();
        let mut args = base.to_vec();
        args.extend(["--mod-snapshot", &snap]);
        if strict {
            args.push("--strict")
        }
        let v = run(&args, ok);
        assert_eq!(v["stages"]["resourceConsistency"], expected, "{v}");
        assert_eq!(v["simulation"]["resourceConsistency"]["status"], expected);
        match expected {
            "mismatch" => {
                assert_eq!(v["simulation"]["status"], "failed");
                assert!(v["diagnostics"].to_string().contains("RES202"))
            }
            "unverified" => {
                assert_eq!(v["simulation"]["status"], "unverified");
                assert!(v["diagnostics"].to_string().contains("RES203"))
            }
            _ => assert_eq!(v["simulation"]["status"], "passed"),
        }
    }
    let legacy = run(&base, true);
    assert!(legacy["stages"].get("resourceConsistency").is_none());
    assert_eq!(legacy["simulation"]["status"], "passed");
}
#[test]
fn snapshot_scope_and_agent() {
    let d = dir("offline");
    let file = format!("{d}/snapshot.json");
    let src = format!("{d}/main.ts");
    let data = json!({"schemaVersion":1,"modFingerprint":"fixture","revision":"1","items":[
        {"id":"TestTank","exists":true,"fields":{"buildCost":0,"speed":60},"missingFields":["maxHealth"]},
        {"id":"MissingTank","exists":false,"fields":{},"missingFields":[]}
    ]});
    fs::write(&file, data.to_string()).unwrap();
    let v = run(
        &[
            "resource",
            "describe",
            "things",
            "TestTank",
            "--mod-snapshot",
            &file,
            "--fields",
            "buildCost,maxHealth",
        ],
        true,
    );
    assert_eq!(v["fields"], json!({"buildCost":0}));
    assert_eq!(v["missingFields"], json!(["maxHealth"]));
    assert_eq!(
        run(&["resource", "get", "Other", "--mod-snapshot", &file], true)["status"],
        "unknown"
    );
    assert_eq!(
        run(
            &["resource", "search", "Tank", "--mod-snapshot", &file],
            true
        )["total"],
        1
    );
    fs::write(&src, r#"UIModule.show_unit_intro("TestTank");"#).unwrap();
    for op in ["context", "inspect", "validate"] {
        let v = run(&["agent", op, &src, "--mod-snapshot", &file], true);
        let ctx = if op == "context" { &v } else { &v["context"] };
        assert_eq!(
            ctx["modResources"]["items"][0]["fields"]["speed"], 60,
            "{v}"
        );
        assert!(!v["diagnostics"].to_string().contains("RES103"));
    }
    fs::write(&src, r#"UIModule.show_unit_intro("MissingTank");"#).unwrap();
    assert!(
        run(&["agent", "validate", &src, "--mod-snapshot", &file], false)["diagnostics"]
            .to_string()
            .contains("RES101")
    );
    for args in [
        vec!["--resources", &file],
        vec!["--resource-provider", "http://localhost"],
        vec!["--resource-provider", "pipe://../x"],
        vec!["--mod-snapshot", &file, "--resource-provider", "pipe://a"],
        vec!["--mod-snapshot", &file, "--fields", "guess"],
        vec!["--record-resources", &file],
    ] {
        let mut a = vec!["resource", "get", "X"];
        a.extend(args);
        run(&a, false);
    }
    let mut bad = data;
    bad["items"][0]["fields"]["speed"] = json!("fast");
    fs::write(&file, bad.to_string()).unwrap();
    run(
        &["resource", "get", "TestTank", "--mod-snapshot", &file],
        false,
    );
}

#[cfg(windows)]
#[test]
fn synthetic_pipe() {
    use std::io::{BufRead, BufReader};
    let mut host = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("resource_pipe.ps1"),
        ])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut endpoint = String::new();
    BufReader::new(host.stdout.take().unwrap())
        .read_line(&mut endpoint)
        .unwrap();
    let pipe = endpoint.trim();
    let v = run(
        &[
            "resource",
            "get",
            "TestTank",
            "--resource-provider",
            pipe,
            "--fields",
            "maxHealth,speed",
        ],
        true,
    );
    assert_eq!(v["fields"], json!({"maxHealth":500}));
    assert_eq!(v["missingFields"], json!(["speed"]));
    let err = run(
        &["resource", "get", "Expired", "--resource-provider", pipe],
        false,
    );
    assert!(err.to_string().contains("-32001"), "{err}");
    assert!(host.wait().unwrap().success());
}

#[test]
#[ignore = "requires trusted SuperWB ResourceHost --fixture"]
fn superwb_fixture() {
    let url = std::env::var("SUPERWB_TEST_PIPE").unwrap();
    assert!(
        run(&["resource", "schema", "--resource-provider", &url], true)["fields"]
            .as_array()
            .unwrap()
            .contains(&json!("maxHealth"))
    );
    assert!(run(&["resource", "info", "--resource-provider", &url], true)["revision"].is_string());
    let d = dir("fixture");
    let file = format!(
        "{d}/{}.json",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let v = run(
        &[
            "resource",
            "get",
            "TestTank",
            "--resource-provider",
            &url,
            "--record-resources",
            &file,
        ],
        true,
    );
    for (k, val) in [("maxHealth", 500), ("buildCost", 800), ("speed", 60)] {
        assert_eq!(v["fields"][k], val)
    }
    assert_eq!(v["fields"]["kindOf"], json!(["VEHICLE"]));
    assert_eq!(
        run(
            &["resource", "describe", "TestTank", "--mod-snapshot", &file],
            true
        )["items"],
        v["items"]
    );
    assert_eq!(
        run(
            &[
                "resource",
                "get",
                "TestUnknown",
                "--resource-provider",
                &url
            ],
            true
        )["fields"],
        json!({})
    );
    assert_eq!(
        run(
            &[
                "resource",
                "get",
                "MissingTank",
                "--resource-provider",
                &url
            ],
            true
        )["exists"],
        false
    );
    assert_eq!(
        run(
            &[
                "resource",
                "search",
                "Test",
                "--resource-provider",
                &url,
                "--limit",
                "1"
            ],
            true
        )["total"],
        2
    );
    let src = format!("{d}/main.ts");
    fs::write(
        &src,
        r#"UIModule.show_unit_intro("TestTank"); UIModule.show_unit_intro("TestUnknown");"#,
    )
    .unwrap();
    let ctx = run(
        &["agent", "context", &src, "--resource-provider", &url],
        true,
    );
    assert_eq!(ctx["modResources"]["items"].as_array().unwrap().len(), 2);
}
