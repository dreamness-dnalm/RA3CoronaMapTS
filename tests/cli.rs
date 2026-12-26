use serde_json::Value;
use std::{fs, process::Command};
fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_ra3ts"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn distribution() {
    let dir = format!("target/package-test-{}", std::process::id());
    let minimal = format!("{dir}/minimal");
    assert!(
        run(&["build", "examples/project/main.ts", &minimal])
            .status
            .success()
    );
    let manifest: Vec<Value> =
        serde_json::from_slice(&fs::read(format!("{minimal}/manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest.len(), 2);
    for (step, name) in manifest.iter().zip(["init.lua", "frame.lua"]) {
        assert_eq!(step["path"], format!("main/{name}"));
        assert!(
            std::path::Path::new(&minimal)
                .join("main")
                .join(name)
                .is_file()
        );
        assert!(!std::path::Path::new(&minimal).join(name).exists());
    }
    assert!(!std::path::Path::new(&minimal).join("lib").exists());
    let result = run(&["build", "examples/project/main.ts", &dir, "--full-stdlib"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let file = |name: &str| fs::read(format!("{dir}/{name}")).unwrap();
    let steps: Vec<Value> = serde_json::from_slice(&file("manifest.json")).unwrap();
    let scripts = corona::library().unwrap();
    assert_eq!(steps.len(), scripts.len() + 2);
    for (step, (phase, path, data)) in steps.iter().zip(scripts) {
        let path = if path == "lib/lua_lib_auto_load.lua" {
            "lib/auto_load/lua_lib_auto_load.lua"
        } else {
            path
        };
        assert_eq!(step["path"], path);
        assert_eq!(step["runOnce"], phase != "frame");
        assert_eq!(step["enabled"], phase != "disabled");
        assert_eq!(step["interval"], 1);
        assert_eq!(file(path), data);
    }
    assert_eq!(steps[steps.len() - 2]["path"], "main/init.lua");
    assert_eq!(steps.last().unwrap()["path"], "main/frame.lua");
    assert!(!file("LICENSE.stdlib").is_empty());
    let bad = format!("{dir}/bad.ts");
    fs::write(&bad, "\nconst u=UnitHelper.get_unit_from_id(7);\nu.kill();").unwrap();
    let result = run(&["check", &bad]);
    assert!(!result.status.success());
    let err: Value = serde_json::from_slice(&result.stderr).unwrap();
    assert_eq!(err["code"], "E212");
    assert_eq!(err["line"], 3);
}

#[test]
fn cli_examples() {
    for path in [
        "counter.ts",
        "filter.ts",
        "units.ts",
        "waves.ts",
        "events.ts",
        "state.ts",
        "project/main.ts",
        "mission/main.ts",
    ] {
        let src = format!("examples/{path}");
        for args in [vec!["check", src.as_str()], vec!["run", src.as_str(), "5"]] {
            let result = run(&args);
            assert!(
                result.status.success(),
                "{path}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
        }
    }
}

#[test]
fn standard_library_report() {
    let result = run(&["stdlib"]);
    assert!(result.status.success());
    let report: Value = serde_json::from_slice(&result.stdout).unwrap();
    let rows = report["scripts"].as_array().unwrap();
    let library = corona::library().unwrap();
    assert_eq!(rows.len(), library.len());
    for (row, (phase, path, bytes)) in rows.iter().zip(library) {
        assert_eq!(row["phase"], phase);
        assert_eq!(row["path"], path);
        assert_eq!(row["source"], "ra3ts");
        assert_ne!(bytes, fs::read(format!("stdlib/{path}")).unwrap());
    }
    assert_eq!(report["ra3ts"], rows.len());
    assert_eq!(report["lua"], 0);
}

#[test]
fn cli_version_matches_package() {
    for flag in ["--version", "-V"] {
        let output = run(&[flag]);
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8(output.stdout).unwrap().trim(),
            format!("ra3ts {}", env!("CARGO_PKG_VERSION"))
        );
    }
}

#[test]
fn solver_absence_is_not_success() {
    let output = Command::new(env!("CARGO_BIN_EXE_ra3ts"))
        .env("RA3TS_Z3", "target/missing-z3-for-integration-test")
        .args(["check", "examples/proofs.ts"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let error: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(error["code"], "E310");
    let ok = Command::new(env!("CARGO_BIN_EXE_ra3ts"))
        .env("RA3TS_Z3", "target/missing-z3-for-integration-test")
        .args(["check", "examples/counter.ts"])
        .output()
        .unwrap();
    assert!(ok.status.success());
}

#[test]
fn verification_cli_reports_and_rejects_before_packaging() {
    let output = run(&["check", "examples/proofs.ts"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(report["solverChecks"].as_u64().unwrap() > 0);
    assert_eq!(report["temporalProperties"], 3);
    let dir = format!("target/bad-proof-{}", std::process::id());
    let src = format!("{dir}.ts");
    fs::write(&src, "prove bad(n:int) requires n==7; {return n<7;}").unwrap();
    let failed = run(&["build", &src, &dir]);
    assert!(!failed.status.success());
    let err: Value = serde_json::from_slice(&failed.stderr).unwrap();
    assert_eq!(err["code"], "E303");
    assert!(
        err["counterexample"]["values"]
            .as_str()
            .unwrap()
            .contains('7')
    );
    assert!(!std::path::Path::new(&dir).exists());
}

#[test]
fn proof_workflow() {
    let base = format!("target/proof-workflow-{}", std::process::id());
    let rules = format!("{base}/rules");
    let entry = format!("{base}/main.ts");
    let out = format!("{base}/out");
    fs::create_dir_all(&rules).unwrap();
    fs::write(format!("{rules}/reward.ts"),"export function reward(n:int):int requires n>=0 && n<=100; ensures result==n*100; {return n*100;}").unwrap();
    fs::write(
        &entry,
        r#"import {reward} from "./rules/reward";
function plain():boolean{return true;}
print(reward(2)); frame {assert(GetFrame()<3);}"#,
    )
    .unwrap();
    let parse = |args: &[&str]| -> Value {
        let r = run(args);
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        serde_json::from_slice(&r.stdout).unwrap()
    };
    assert!(parse(&["prove", &entry])["solverChecks"].as_u64().unwrap() > 0);
    let c = parse(&["coverage", &entry]);
    assert_eq!(c["percent"], 50.0);
    assert_eq!(c["functions"][1]["line"], 2);
    assert_eq!(parse(&["verify", &entry, "2"])["frames"], 2);
    assert!(!run(&["verify", &entry, "3"]).status.success());
    assert!(
        !run(&["build", &entry, &out, "--strict-proof"])
            .status
            .success()
    );
    assert!(!std::path::Path::new(&out).exists());
    assert!(
        run(&[
            "build",
            &entry,
            &out,
            "--strict-proof",
            "--core",
            &rules,
            "--full-stdlib"
        ])
        .status
        .success()
    );
    assert_eq!(
        parse(&["prove", "--all", &base])["entries"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    fs::write(format!("{base}/bad.ts"), "prove bad(x:boolean){return x;}").unwrap();
    let failed = run(&["prove", "--all", &base]);
    assert!(!failed.status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&failed.stderr).unwrap()["errors"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn language_manual_examples() {
    let text = include_str!("../LANGUAGE.md").replace("\r\n", "\n");
    let dir = format!("target/manual-test-{}", std::process::id());
    fs::create_dir_all(&dir).unwrap();
    let mut count = 0;
    for block in text.split("```ts\n").skip(1) {
        let (code, _) = block.split_once("\n```").expect("unterminated example");
        let file = if code.starts_with("export function ready") {
            format!("{dir}/rules.ts")
        } else {
            format!("{dir}/example{count}.ts")
        };
        fs::write(&file, code).unwrap();
        let result = run(&["run", &file, "5"]);
        assert!(
            result.status.success(),
            "{code}\n{}",
            String::from_utf8_lossy(&result.stderr)
        );
        count += 1;
    }
    assert!(count >= 23);
}

#[test]
fn offline_inspection() {
    let query = |args: &[&str]| -> Value {
        let r = run(args);
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        serde_json::from_slice(&r.stdout).unwrap()
    };
    let api = query(&["api", "UnitHelper.get_unit_from_name", "--json"]);
    let item = &api["items"][0];
    assert_eq!(item["returns"], "Unit|nil");
    assert_eq!(item["parameters"][0], "string");
    assert!(
        item["documentation"]
            .as_str()
            .unwrap()
            .contains("@param name")
    );
    let desc = query(&["describe", "SchedulerModule.delay_call", "--json"]);
    assert_eq!(desc["bounds"][0]["min"], 1);
    assert_eq!(desc["bounds"][0]["target"], "1");
    assert_eq!(
        query(&["describe", "GetFrame", "--json"])["bounds"][0]["target"],
        "result"
    );
    let unit = query(&["describe", "Unit:hunt", "--json"]);
    assert_eq!(unit["file"], "stdlib/objects/Unit_attack_part.ts");
    let r = run(&["source", "Unit:is_alive", "--lua"]);
    let lua = String::from_utf8(r.stdout).unwrap();
    assert!(lua.contains("UnitModule.alive") && !lua.contains(":sell("));
    assert!(!run(&["source", "GetFrame", "--lua"]).status.success());
    assert!(!run(&["describe", "Unit:missing"]).status.success());
    let dir = format!("target/export-{}", std::process::id());
    assert_eq!(query(&["stdlib", "--export", &dir])["scripts"], 116);
    for path in [
        "helpers/UnitHelper.ts",
        "native/engine.d.ts",
        "order.txt",
        "LICENSE",
    ] {
        assert_eq!(
            fs::read(format!("{dir}/{path}")).unwrap(),
            fs::read(format!("stdlib/{path}")).unwrap()
        );
    }
    assert!(!run(&["stdlib", "--export", &dir]).status.success());
}

#[test]
fn proof_lock_lifecycle() {
    let root = format!("target/lock-test-{}", std::process::id());
    fs::create_dir_all(&root).unwrap();
    let path = format!("{root}/main.ts");
    let prop = format!("{root}/prop.ts");
    let original = "// @requirement ECON-1\nfunction pay(n:int):int requires n>=0; ensures result==n; {return n;}";
    fs::write(&path, original).unwrap();
    fs::write(&prop, "prove safe(x:boolean){return x || !x;}").unwrap();
    let check = |mode: &str, ok: bool| -> Value {
        let r = run(&["prove", mode, &root]);
        assert_eq!(
            r.status.success(),
            ok,
            "{} {}",
            String::from_utf8_lossy(&r.stderr),
            String::from_utf8_lossy(&r.stdout)
        );
        serde_json::from_slice(if ok { &r.stdout } else { &r.stderr }).unwrap()
    };
    assert_eq!(check("--baseline", true)["revision"], 1);
    check("--baseline", false);
    assert_eq!(check("--locked", true)["changes"], serde_json::json!([]));
    fs::write(&path, original.replace("n>=0", "n>0")).unwrap();
    assert_eq!(
        check("--locked", false)["changes"][0]["status"],
        "strongerPrecondition"
    );
    fs::write(&path, original.replace("result==n", "result>=n")).unwrap();
    assert_eq!(check("--diff", true)["blocked"], true);
    assert_eq!(
        check("--locked", false)["changes"][0]["status"],
        "weakerPostcondition"
    );
    fs::write(&path, original.replace("result==n", "n==result")).unwrap();
    check("--locked", true);
    fs::write(&prop, "prove safe(x:boolean){return x;}").unwrap();
    assert!(
        !check("--locked", false)["errors"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(
        !run(&["prove", "--baseline", &root, "--update"])
            .status
            .success()
    );
    fs::remove_file(&prop).unwrap();
    let r = check("--locked", false);
    assert!(
        r["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["status"] == "removed")
    );
    assert!(
        run(&["prove", "--baseline", &root, "--update"])
            .status
            .success()
    );
    assert_eq!(
        check("--history", true)["history"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    check("--locked", true);
}
