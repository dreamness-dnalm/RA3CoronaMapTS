use serde_json::{Value, json};
use std::{fs, path::PathBuf, process::Command};
struct Fixture(PathBuf);
impl Fixture {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("ra3ts-evidence-{name}-{}", std::process::id()));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn cli(&self, args: &[&str], success: bool) -> Vec<u8> {
        let out = Command::new(env!("CARGO_BIN_EXE_ra3ts"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.success(), success, "{args:?} {out:?}");
        if success { out.stdout } else { out.stderr }
    }
    fn expect(&self, args: &[&str], status: &str) -> Value {
        let mut a = vec!["evidence"];
        a.extend(args);
        a.push("--json");
        let v: Value = serde_json::from_slice(&self.cli(&a, status == "intact")).unwrap();
        assert_eq!(v["status"], status, "{v}");
        v
    }
    fn put(&self, file: &str, v: Value) {
        fs::write(self.0.join(file), v.to_string()).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
#[test]
#[ignore = "Set RA3VM_EXE to a trusted local VM"]
fn vm_identity() {
    let f = Fixture::new("vm");
    let exe = std::env::var("RA3VM_EXE").unwrap();
    fs::write(f.0.join("main.ts"), include_str!("../examples/vm/main.ts")).unwrap();
    f.put(
        "ra3ts.json",
        json!({"schemaVersion":1,"entry":"main.ts","outDir":"out"}),
    );
    let spec = include_str!("../examples/vm/scenario.json");
    for (name, scenario, ok) in [
        ("pass", spec.to_owned(), true),
        ("fail", spec.replace("525", "526"), false),
    ] {
        fs::write(f.0.join("scenario.json"), scenario).unwrap();
        let bytes = f.cli(
            &[
                "agent",
                "verify",
                "--project",
                "ra3ts.json",
                "--ra3vm",
                &exe,
                "--scenario",
                "scenario.json",
                "--strict",
                "--json",
            ],
            ok,
        );
        fs::write(f.0.join("v.json"), bytes).unwrap();
        f.cli(&["build", "--project", "ra3ts.json"], true);
        let m = f.expect(
            &[
                "create",
                name,
                "--verify",
                "v.json",
                "--build-info",
                "out/build-info.json",
                "--source-map",
                "out/source-map.json",
            ],
            "intact",
        );
        assert_eq!(m["buildMatch"], "matched", "{m}");
        assert_eq!(m["business"], if ok { "passed" } else { "failed" });
        assert_eq!(m, f.expect(&["check", name], "intact"));
    }
    f.cli(&["build", "--project", "ra3ts.json", "--debug"], true);
    f.expect(
        &[
            "create",
            "mixed",
            "--verify",
            "v.json",
            "--build-info",
            "out/build-info.json",
        ],
        "mismatch",
    );
    f.expect(&["check", "mixed"], "mismatch");
    fs::write(f.0.join("main.ts"), "assert(true);").unwrap();
    f.cli(&["build", "--project", "ra3ts.json"], true);
    f.expect(
        &[
            "create",
            "changed",
            "--verify",
            "v.json",
            "--source-map",
            "out/source-map.json",
        ],
        "mismatch",
    );
}
#[test]
fn actual_build_and_diagnose() {
    let f = Fixture::new("build");
    fs::write(f.0.join("main.ts"), "assert(true);").unwrap();
    f.cli(&["build", "main.ts", "out", "--debug"], true);
    let a = [
        "create",
        "bundle",
        "--build-info",
        "out/build-info.json",
        "--source-map",
        "out/source-map.json",
    ];
    let m = f.expect(&a, "intact");
    assert_eq!(m["buildMatch"], "matched");
    assert!(m["buildId"].is_string());
    assert_eq!(fs::read_dir(f.0.join("bundle")).unwrap().count(), 3);
    f.expect(&a, "exists");
    fs::write(f.0.join("log.txt"), "no trace").unwrap();
    fs::write(
        f.0.join("d.json"),
        f.cli(&["diagnose", "out", "log.txt", "--json"], true),
    )
    .unwrap();
    let d = f.expect(
        &[
            "create",
            "diag",
            "--diagnose",
            "d.json",
            "--source-map",
            "out/source-map.json",
        ],
        "intact",
    );
    assert_eq!(d["buildMatch"], "unknown");
    f.put(
        "legacy.json",
        json!({"events":[],"diagnostics":[],"sourceMapSha256":m["entries"][1]["sha256"]}),
    );
    let legacy = f.expect(
        &[
            "create",
            "legacy",
            "--diagnose",
            "legacy.json",
            "--source-map",
            "out/source-map.json",
        ],
        "intact",
    );
    assert_eq!(legacy["buildMatch"], "unknown");
    let log = format!(
        "[RA3TS] {}",
        json!({"buildId":m["buildId"],"frame":1,"kind":"sample"})
    );
    fs::write(f.0.join("log.txt"), &log).unwrap();
    let mut report: Value =
        serde_json::from_slice(&f.cli(&["diagnose", "out", "log.txt", "--json"], true)).unwrap();
    assert_eq!(report["logSha256"], corona::digest(log.as_bytes()));
    f.put("d.json", report.clone());
    let matched = f.expect(
        &[
            "create",
            "traced",
            "--diagnose",
            "d.json",
            "--build-info",
            "out/build-info.json",
        ],
        "intact",
    );
    assert_eq!(matched["buildMatch"], "matched");
    report["events"][0]["record"]["buildId"] = json!("other");
    f.put("d.json", report);
    f.expect(&["create", "wronglog", "--diagnose", "d.json"], "mismatch");
    f.put("c.json",json!({"buildId":"other","beforeAfter":{"status":"equal"},"afterReal":{"status":"equal"},"beforeReal":{"status":"equal"}}));
    let mixed = f.expect(
        &[
            "create",
            "comparison",
            "--source-map",
            "out/source-map.json",
            "--compare",
            "c.json",
        ],
        "intact",
    );
    assert_eq!(mixed["buildMatch"], "unknown");
    assert_eq!(mixed["buildId"], m["buildId"]);
    assert_eq!(mixed["entries"][0]["identity"]["scope"], "comparison");
    fs::remove_dir_all(f.0.join("out")).unwrap();
    assert_eq!(f.expect(&["check", "bundle"], "intact"), m);
    fs::write(f.0.join("bundle/source-map.json"), "broken").unwrap();
    f.expect(&["check", "bundle"], "tampered");
    fs::remove_file(f.0.join("bundle/source-map.json")).unwrap();
    f.expect(&["check", "bundle"], "missing");
}
#[test]
fn outcomes_and_paths() {
    let f = Fixture::new("outcomes");
    f.put("v.json", json!({"ok":false}));
    f.put("c.json",json!({"beforeAfter":{"status":"different"},"afterReal":{"status":"incomplete"},"beforeReal":{"status":"incomparable"}}));
    let m = f.expect(
        &[
            "create",
            "case",
            "--verify",
            "v.json",
            "--compare",
            "c.json",
        ],
        "intact",
    );
    assert_eq!(m["business"], "failed");
    assert_eq!(m["buildMatch"], "unknown");
    assert_eq!(m, f.expect(&["check", "case"], "intact"));
    let mut index: Value =
        serde_json::from_slice(&fs::read(f.0.join("case/manifest.json")).unwrap()).unwrap();
    for entry in index["entries"].as_array_mut().unwrap() {
        entry.as_object_mut().unwrap().remove("identity");
    }
    index["entriesSha256"] = json!(corona::digest(
        &serde_json::to_vec(&index["entries"]).unwrap()
    ));
    f.put("case/manifest.json", index.clone());
    assert_eq!(f.expect(&["check", "case"], "intact"), m);
    index["entries"][0]["path"] = json!("../c.json");
    f.put("case/manifest.json", index);
    f.expect(&["check", "case"], "tampered");
    f.expect(&["create", "../bad", "--verify", "v.json"], "unsafePath");
    f.expect(&["create", "bad", "--verify", "../v.json"], "unsafePath");
    f.expect(&["create", "bad", "--verify", "missing.json"], "missing");
    f.expect(
        &["create", "bad", "--diagnose", "v.json"],
        "invalidEvidence",
    );
    assert!(!f.0.join("bad").exists());
    f.put(
        "d.json",
        json!({"buildId":"a","buildMatch":"matched","events":[],"diagnostics":[]}),
    );
    f.put("v.json", json!({"ok":true,"buildId":"b"}));
    f.expect(
        &[
            "create",
            "conflict",
            "--verify",
            "v.json",
            "--diagnose",
            "d.json",
        ],
        "mismatch",
    );
    f.expect(&["check", "conflict"], "mismatch");
}
#[test]
fn map_digest_and_version() {
    let f = Fixture::new("digest");
    f.put(
        "info.json",
        json!({"format":1,"debug":{"buildId":"same"},"sourceMapSha256":"0".repeat(64)}),
    );
    f.put(
        "map.json",
        json!({"format":1,"buildId":"same","scripts":{},"locations":[]}),
    );
    f.expect(
        &[
            "create",
            "case",
            "--source-map",
            "map.json",
            "--build-info",
            "info.json",
        ],
        "mismatch",
    );
    f.put(
        "case/manifest.json",
        json!({"format":"ra3ts.evidence","schemaVersion":2}),
    );
    f.expect(&["check", "case"], "unsupportedVersion");
}
#[test]
fn reject_directory_link() {
    let f = Fixture::new("link");
    let outside = Fixture::new("outside");
    outside.put("v.json", json!({"ok":true}));
    let link = f.0.join("link");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside.0, &link).unwrap();
    #[cfg(windows)]
    assert!(
        Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(&link)
            .arg(&outside.0)
            .output()
            .unwrap()
            .status
            .success()
    );
    f.expect(&["create", "bad", "--verify", "link/v.json"], "unsafePath");
    f.expect(
        &["create", "link/bad", "--verify", "link/v.json"],
        "unsafePath",
    );
    assert!(!outside.0.join("bad").exists());
}
