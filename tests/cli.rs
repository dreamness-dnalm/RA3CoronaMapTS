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
    let result = run(&["build", "examples/project/main.ts", &dir]);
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
        assert_eq!(step["path"], path);
        assert_eq!(step["runOnce"], phase != "frame");
        assert_eq!(step["enabled"], phase != "disabled");
        assert_eq!(step["interval"], 1);
        assert_eq!(file(path), data);
    }
    assert_eq!(steps[steps.len() - 2]["path"], "init.lua");
    assert_eq!(steps.last().unwrap()["path"], "frame.lua");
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
    assert_eq!(rows.len(), corona::LEGACY_LIBRARY.len());
    let mut migrated = 0;
    for (row, &(phase, path, original)) in rows.iter().zip(corona::LEGACY_LIBRARY) {
        assert_eq!(row["phase"], phase);
        assert_eq!(row["path"], path);
        let changed = corona::library()
            .unwrap()
            .into_iter()
            .find(|s| s.1 == path)
            .unwrap()
            .2
            != original;
        assert_eq!(row["source"], if changed { "ra3ts" } else { "lua" });
        migrated += usize::from(changed);
    }
    assert_eq!(report["ra3ts"], migrated);
    assert_eq!(report["lua"], rows.len() - migrated);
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
