use std::{fs, process::Command};

#[test]
fn map_root_discovery_and_overrides() {
    let root = std::env::current_dir()
        .unwrap()
        .join(format!("target/superwb-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let write = |name: &str, text: &str| fs::write(root.join(name), text).unwrap();
    let run = |args: &[&str], success: bool| {
        let output = Command::new(env!("CARGO_BIN_EXE_ra3ts"))
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            output.status.success(),
            success,
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    fs::create_dir(root.join(".ra3ts")).unwrap();
    write(
        ".ra3ts/ra3ts.json",
        include_str!("../examples/superwb/ra3ts/ra3ts.json"),
    );
    write("main.ts", "print(1);");
    run(&["check"], false);
    write("地图.RA3MSLN", "");
    write(
        "ra3ts.json",
        r#"{"schemaVersion":1,"entry":"main.ts","outDir":"old"}"#,
    );
    write(".ra3ts/main.ts", "print(2);");
    write(
        ".ra3ts/context.json",
        include_str!("../examples/context/context.json"),
    );
    run(&["build"], false);
    fs::create_dir_all(root.join("ra3ts/src")).unwrap();
    write("ra3ts/main.ts", "print(3);");
    run(&["build"], false);
    write(
        "ra3ts/src/main.ts",
        include_str!("../examples/superwb/ra3ts/src/main.ts"),
    );
    run(&["build"], true);
    assert!(root.join("ra3ts/compiled/manifest.json").is_file());
    write(
        "ra3ts/context.json",
        include_str!("../examples/superwb/ra3ts/context.json"),
    );
    let legacy = r#"{"schemaVersion":1,"entry":"main.ts","outDir":"dist","context":"context.json","custom":42}"#;
    write("ra3ts/ra3ts.json", legacy);
    write("ra3ts/main.ts", "invalid !!!");
    write("ra3ts/compiled/ignored.ts", "invalid !!!");
    run(&["build"], true);
    run(
        &["build", "--project", "ra3ts/ra3ts.json", "--check-build"],
        true,
    );
    assert_eq!(
        fs::read_to_string(root.join("ra3ts/ra3ts.json")).unwrap(),
        legacy
    );
    for dir in ["old", "dist", ".ra3ts/dist", "ra3ts/dist"] {
        assert!(!root.join(dir).exists());
    }
    write(
        "ra3ts/ra3ts.json",
        include_str!("../examples/superwb/ra3ts/ra3ts.json"),
    );
    for command in ["check", "run", "coverage", "verify", "prove"] {
        run(&[command], true);
    }
    run(&["prove", "--all"], true);
    run(&["prove", "--all", "."], true);
    run(&["context", "info"], true);
    run(&["dependencies", "--json"], true);
    run(&["build"], true);
    run(&["build", "--check-build"], true);
    write("ra3ts/ra3ts.json", "invalid");
    run(&["check"], false);
    fs::remove_file(root.join("地图.RA3MSLN")).unwrap();
    run(&["build"], true);
    assert!(root.join("old/manifest.json").is_file());
    fs::remove_dir_all(root).unwrap();
}
