use corona::{API, compile_file, library, run_program};
use serde_json::{Value, json};
use std::{env, fs, path::Path, process::ExitCode};
fn build(dir: &Path, p: corona::Program) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let mut steps = vec![];
    for (phase, path, data) in library().map_err(|e| std::io::Error::other(e.to_string()))? {
        let file = dir.join(path);
        fs::create_dir_all(file.parent().unwrap())?;
        fs::write(file, data)?;
        steps.push(
            json!({"path":path,"enabled":phase!="disabled","runOnce":phase!="frame","interval":1}),
        );
    }
    for (file, once, s) in [("init.lua", true, p.init), ("frame.lua", false, p.frame)] {
        if !s.is_empty() {
            fs::write(dir.join(file), s)?;
            steps.push(json!({"path":file,"enabled":true,"runOnce":once,"interval":1}));
        }
    }
    fs::write(
        dir.join("LICENSE.stdlib"),
        include_bytes!("../stdlib/LICENSE"),
    )?;
    fs::write(
        dir.join("manifest.json"),
        serde_json::to_vec_pretty(&steps)?,
    )?;
    Ok(())
}
fn cli() -> Result<(), Value> {
    let a: Vec<_> = env::args().skip(1).collect();
    let io = |e: std::io::Error| json!({"code":"E001","message":e.to_string()});
    let usage = json!({"usage":"ra3ts --version | check FILE | build FILE DIR | run FILE [FRAMES] | api [FILTER] | stdlib"});
    if a == ["--version"] || a == ["-V"] {
        println!("ra3ts {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if a == ["stdlib"] {
        println!("{}", corona::library_status()?);
        return Ok(());
    }
    if a.first().is_some_and(|s| s == "api") {
        for line in API
            .lines()
            .chain(corona::ENUMS.lines())
            .chain(corona::MEMBERS.lines())
            .filter(|s| s.contains(a.get(1).map_or("", String::as_str)))
        {
            println!("{line}")
        }
        return Ok(());
    }
    if a.len() < 2 {
        return Err(usage);
    }
    let program = compile_file(&a[1])?;
    match a[0].as_str() {
        "check" if a.len() == 2 => {
            let p = program;
            let obligations: u64 = p
                .checks
                .iter()
                .filter_map(|v| v["obligations"].as_u64())
                .sum();
            let properties = p
                .checks
                .iter()
                .filter(|v| v.get("property").is_some())
                .count();
            println!(
                "{}",
                json!({"ok":true,"proofCases":p.cases,"solverChecks":obligations,"temporalProperties":properties,"verification":p.checks})
            );
        }
        "build" if a.len() == 3 => build(Path::new(&a[2]), program).map_err(io)?,
        "run" if a.len() <= 3 => run_program(
            &program,
            a.get(2)
                .map_or(Ok(1), |s| s.parse())
                .map_err(|_| json!({"code":"E002","message":"帧数应为非负整数"}))?,
        )?,
        _ => return Err(usage),
    }
    Ok(())
}
fn main() -> ExitCode {
    match cli() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
