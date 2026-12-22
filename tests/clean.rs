use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn run(dir: &Path, args: &[&str], ok: bool) {
    let output = Command::new(env!("CARGO_BIN_EXE_ra3ts"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(
        output.status.success(),
        ok,
        "{args:?} {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
fn setup(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!(
        "ra3ts-clean-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&d).unwrap();
    fs::write(d.join("main.ts"), "let x = 1; frame { x = x + 1; }").unwrap();
    fs::write(
        d.join("ra3ts.json"),
        r#"{"schemaVersion":1,"entry":"main.ts","outDir":"dist"}"#,
    )
    .unwrap();
    d
}
#[test]
fn rebuild_and_clean() {
    let d = setup("rebuild");
    let out = d.join("dist");
    run(&d, &["build", "--full-stdlib"], true);
    let script = out.join("lib/_meta/_meta.lua");
    let saved = fs::read(&script).unwrap();
    fs::write(out.join("main/custom.lua"), "custom").unwrap();
    run(&d, &["build"], true);
    assert!(!out.join("lib").exists());
    run(&d, &["build"], true);
    run(&d, &["build", "--check-build"], true);
    fs::create_dir_all(script.parent().unwrap()).unwrap();
    fs::write(&script, &saved).unwrap();
    run(&d, &["build", "--check-build"], false);
    assert_eq!(fs::read(&script).unwrap(), saved);
    run(&d, &["build", "--clean"], true);
    assert!(!script.exists());
    fs::write(d.join("main.ts"), "let x = ;").unwrap();
    run(&d, &["build", "--clean"], false);
    assert!(out.join("main/frame.lua").exists());
    fs::write(d.join("main.ts"), "let x = 1;").unwrap();
    run(&d, &["build"], true);
    assert!(!out.join("main/frame.lua").exists());
    run(&d, &["clean", "--project", "ra3ts.json"], true);
    assert!(!out.join("manifest.json").exists());
    assert!(!out.join("main/init.lua").exists());
    assert_eq!(fs::read(out.join("main/custom.lua")).unwrap(), b"custom");
    run(&d, &["clean", "dist"], true);
    fs::remove_dir_all(d).unwrap();
}
#[test]
fn legacy_and_untrusted_manifest() {
    let d = setup("legacy");
    let out = d.join("dist");
    run(&d, &["build"], true);
    let set_manifest = |name: &str| {
        let bytes = serde_json::to_vec(&json!([{"path":name},{"path":"main/frame.lua"}])).unwrap();
        let info = out.join("build-info.json");
        let mut v: Value = serde_json::from_slice(&fs::read(&info).unwrap()).unwrap();
        v["manifestSha256"] = json!(corona::digest(&bytes));
        fs::write(info, v.to_string()).unwrap();
        fs::write(out.join("manifest.json"), bytes).unwrap();
    };
    fs::rename(out.join("main/init.lua"), out.join("init.lua")).unwrap();
    set_manifest("init.lua");
    run(&d, &["build"], true);
    assert!(!out.join("init.lua").exists());
    set_manifest("../main.ts");
    run(&d, &["clean", "dist"], false);
    assert!(d.join("main.ts").exists() && out.join("main/frame.lua").exists());
    fs::remove_dir_all(d).unwrap();
}

#[cfg(windows)]
#[test]
fn locked_output_rolls_back_prior_files() {
    use std::os::windows::fs::OpenOptionsExt;
    let d = setup("locked");
    run(&d, &["build"], true);
    let locked = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(d.join("dist/manifest.json"))
        .unwrap();
    run(&d, &["clean"], false);
    drop(locked);
    run(&d, &["build", "--check-build"], true);
    assert!(!d.join("dist/.ra3ts-install").exists());
    fs::remove_dir_all(d).unwrap();
}
