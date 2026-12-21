mod commands;
mod lock;
use corona::{API, compile_file, library, run_program};
use serde_json::{Value, json};
use std::{env, fs, path::Path, process::ExitCode};
fn build(dir: &Path, p: corona::Program, full: bool) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let mut steps = vec![];
    let scripts = if full {
        library().map(|all| {
            all.into_iter()
                .map(|(phase, path, data)| {
                    (phase, path, std::str::from_utf8(data).unwrap().to_owned())
                })
                .collect()
        })
    } else {
        corona::library_for(&p)
    };
    for (phase, path, data) in scripts.map_err(|e| std::io::Error::other(e.to_string()))? {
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
    let usage = json!({"usage":"ra3ts --version | check FILE | prove FILE | prove --all [DIR] | prove --baseline|--diff|--locked|--history [DIR] [--update] | coverage FILE | verify FILE [FRAMES] | build FILE DIR [--full-stdlib] [--strict-proof [--core PATH]...] | run FILE [FRAMES] | api [FILTER] [--json] | source NAME [--lua] | describe NAME [--json] | stdlib [--export DIR]"});
    if a == ["--version"] || a == ["-V"] {
        println!("ra3ts {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if a == ["stdlib"] {
        println!("{}", corona::library_status()?);
        return Ok(());
    }
    match a.as_slice() {
        [cmd, flag, dir] if cmd == "stdlib" && flag == "--export" => {
            println!("{}", corona::inspect::export(Path::new(dir))?);
            return Ok(());
        }
        [cmd, name, flags @ ..] if cmd == "source" && (flags.is_empty() || flags == ["--lua"]) => {
            println!("{}", corona::inspect::source(name, !flags.is_empty())?);
            return Ok(());
        }
        [cmd, name, flags @ ..]
            if cmd == "describe" && (flags.is_empty() || flags == ["--json"]) =>
        {
            let v = corona::inspect::describe(name)?;
            if flags.is_empty() {
                commands::print_description(&v);
            } else {
                println!("{v}");
            }
            return Ok(());
        }
        [cmd, args @ ..] if cmd == "api" && args.iter().any(|x| x == "--json") => {
            let filters: Vec<_> = args.iter().filter(|x| *x != "--json").collect();
            if args.len() != filters.len() + 1 || filters.len() > 1 {
                return Err(usage);
            }
            println!(
                "{}",
                corona::inspect::api(filters.first().map_or("", |s| s.as_str()))
            );
            return Ok(());
        }
        [cmd, ..] if matches!(cmd.as_str(), "source" | "describe" | "stdlib") => return Err(usage),
        _ => (),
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
    if a[0] == "prove"
        && matches!(
            a[1].as_str(),
            "--baseline" | "--diff" | "--locked" | "--history"
        )
    {
        return lock::run(&a[1..]);
    }
    if a[0] == "prove" && a[1] == "--all" && a.len() <= 3 {
        return commands::all(Path::new(a.get(2).map_or(".", String::as_str)));
    }
    let program = compile_file(&a[1])?;
    match a[0].as_str() {
        "check" | "prove" if a.len() == 2 => println!("{}", commands::report(&program)),
        "coverage" if a.len() == 2 => println!("{}", commands::coverage(&program, &[])?),
        "verify" if a.len() <= 3 => {
            let frames = a
                .get(2)
                .map_or(Ok(1), |n| n.parse::<usize>())
                .map_err(|_| json!({"code":"E002","message":"帧数应为非负整数"}))?;
            corona::verify_program(&program, frames)?;
            let mut report = commands::report(&program);
            report["frames"] = json!(frames);
            report["coverage"] = commands::coverage(&program, &[])?;
            println!("{report}");
        }
        "build" if a.len() >= 3 => {
            let mut flags = a[3..].iter();
            let (mut full, mut strict) = (false, false);
            let mut cores = vec![];
            while let Some(flag) = flags.next() {
                match flag.as_str() {
                    "--full-stdlib" => full = true,
                    "--strict-proof" => strict = true,
                    "--core" => cores.push(
                        fs::canonicalize(flags.next().ok_or_else(|| usage.clone())?).map_err(io)?,
                    ),
                    _ => return Err(usage),
                }
            }
            if strict {
                let c = commands::coverage(&program, &cores)?;
                if c["total"] == 0 || c["total"] != c["covered"] {
                    return Err(
                        json!({"code":"E340","message":"严格构建要求选定范围内每个函数都有已验证契约，或使用 --core 选择业务模块","coverage":c}),
                    );
                }
            } else if !cores.is_empty() {
                return Err(usage);
            }
            build(Path::new(&a[2]), program, full).map_err(io)?
        }
        "run" if a.len() <= 3 => run_program(
            &program,
            a.get(2)
                .map_or(Ok(1), |s| s.parse())
                .map_err(|_| json!({"code":"E002","message":"甯ф暟搴斾负闈炶礋鏁存暟"}))?,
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
