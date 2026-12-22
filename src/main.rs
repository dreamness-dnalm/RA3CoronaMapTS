mod commands;
mod lock;
mod logs;
use corona::{API, context::CompilerSession, library, run_program};
use serde_json::{Value, json};
use std::{env, fs, path::Path, process::ExitCode};
fn build(
    dir: &Path,
    p: corona::Program,
    full: bool,
    session: &CompilerSession,
    compare: bool,
) -> Result<(), Value> {
    let mut info = json!({"format":1,"version":env!("CARGO_PKG_VERSION"),"context":session.provenance(),"sources":p.sources,"verification":commands::report(&p),"warnings":p.warnings,"fullStdlib":full,"enumOptimization":p.enum_stats.json()});
    let io = |e: std::io::Error| json!({"code":"E001","message":e.to_string()});
    let emit = |path: &Path, bytes: &[u8]| -> Result<(), Value> {
        if compare {
            let current = fs::read(path).map_err(|e| {
                json!({
                    "code":"E347",
                    "message":format!("构建产物缺失或无法读取，请重新编译：{}（{e}）", path.display()),
                    "path":path.to_string_lossy(),
                    "checkBuild":true
                })
            })?;
            if current != bytes {
                return Err(json!({
                    "code":"E347",
                    "message":format!("构建产物已过期或被修改，请重新编译 {}", path.display()),
                    "path":path.to_string_lossy(),
                    "checkBuild":true
                }));
            }
            Ok(())
        } else {
            fs::create_dir_all(path.parent().unwrap()).map_err(io)?;
            fs::write(path, bytes).map_err(io)
        }
    };
    let metadata = dir.join("build-info.json");
    if !compare && metadata.try_exists().map_err(io)? {
        fs::remove_file(&metadata).map_err(io)?;
    }
    let mut hashes = json!({});
    for (file, code) in [("init.lua", &p.init), ("frame.lua", &p.frame)] {
        if !code.is_empty() {
            hashes[file] = json!(corona::digest(code.as_bytes()));
        }
    }
    let mapping =
        serde_json::to_vec_pretty(&json!({"format":1,"scripts":hashes,"locations":p.locations}))
            .unwrap();
    info["sourceMapSha256"] = json!(corona::digest(&mapping));
    emit(&dir.join("source-map.json"), &mapping)?;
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
        corona::link_with_stats(&p, Some(&mut info["enumOptimization"]))
    };
    for (phase, path, data) in scripts
        .map_err(|e| std::io::Error::other(e.to_string()))
        .map_err(io)?
    {
        // RA3 executes scripts before child folders at every level.
        let path = match path {
            "lib/lua_lib_auto_load.lua" => "lib/auto_load/lua_lib_auto_load.lua",
            other => other,
        };
        let file = dir.join(path);
        emit(&file, data.as_bytes())?;
        steps.push(
            json!({"path":path,"enabled":phase!="disabled","runOnce":phase!="frame","interval":1}),
        );
    }
    for (file, once, s) in [("init.lua", true, p.init), ("frame.lua", false, p.frame)] {
        if !s.is_empty() {
            let file = format!("main/{file}");
            emit(&dir.join(&file), s.as_bytes())?;
            steps.push(json!({"path":file,"enabled":true,"runOnce":once,"interval":1}));
        }
    }
    emit(
        &dir.join("LICENSE.stdlib"),
        include_bytes!("../stdlib/LICENSE"),
    )?;
    let manifest = serde_json::to_vec_pretty(&steps)
        .map_err(|e| json!({"code":"E001","message":e.to_string()}))?;
    emit(&dir.join("manifest.json"), &manifest)?;
    info["manifestSha256"] = json!(corona::digest(&manifest));
    emit(
        &metadata,
        &serde_json::to_vec_pretty(&info)
            .map_err(|e| json!({"code":"E001","message":e.to_string()}))?,
    )?;
    if compare {
        println!(
            "{}",
            json!({"ok":true,"current":true,"context":session.provenance(),"manifestSha256":info["manifestSha256"]})
        );
    }
    Ok(())
}
mod project_cli;
fn checked(session: &CompilerSession, path: impl AsRef<Path>) -> Result<corona::Program, Value> {
    let program = session.compile_file(path)?;
    for warning in &program.warnings {
        eprintln!("{warning}");
    }
    Ok(program)
}
fn cli() -> Result<(), Value> {
    let mut a: Vec<_> = env::args().skip(1).collect();
    let io = |e: std::io::Error| json!({"code":"E001","message":e.to_string()});
    let usage = json!({"usage":"ra3ts [command] [--project FILE] [--context FILE] | logs DIR LOG | locate DIR LUA LINE | capabilities --json | dependencies [FILE] [--json] | context info|validate|list|search|describe | --version | check FILE | prove FILE | prove --all [DIR] | prove --baseline|--diff|--locked|--history [DIR] [--update] | coverage FILE | verify FILE [FRAMES] | build FILE DIR [--check-build] [--full-stdlib] [--strict-proof|--strict-ensures [--core PATH]...] | run FILE [FRAMES] | api [FILTER] [--json] | source NAME [--lua] | describe NAME [--json] | stdlib [--export DIR]"});
    if matches!(a.first().map(String::as_str), Some("logs" | "locate")) {
        println!("{}", logs::read(&a, &usage)?);
        return Ok(());
    }
    if a == ["--version"] || a == ["-V"] {
        println!("ra3ts {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if a == ["capabilities", "--json"] || a == ["capabilities"] {
        println!(
            "{}",
            json!({"version":env!("CARGO_PKG_VERSION"),"contextSchemaVersions":[1],"features":{"projectContext":true,"mapFacts":true,"checkBuild":true,"dependencies":true,"resourceFacts":true,"sourceMap":true,"logs":true,"apiEffects":true,"strictEnsures":true}})
        );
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
    if a.is_empty() {
        return Err(usage);
    }
    let Some(session) = project_cli::load(&mut a)? else {
        return Ok(());
    };
    if a[0] == "dependencies" && a.len() == 2 {
        println!("{}", session.dependencies(&a[1])?);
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
        return lock::run(&a[1..], &session);
    }
    if a[0] == "prove" && a[1] == "--all" && a.len() <= 3 {
        return commands::all(Path::new(a.get(2).map_or(".", String::as_str)), &session);
    }
    let program = checked(&session, &a[1])?;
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
            let mut ensure = false;
            let mut compare = false;
            let (mut full, mut strict) = (false, false);
            let mut cores = vec![];
            while let Some(flag) = flags.next() {
                match flag.as_str() {
                    "--check-build" => compare = true,
                    "--full-stdlib" => full = true,
                    "--strict-proof" => strict = true,
                    "--strict-ensures" => {
                        strict = true;
                        ensure = true;
                    }
                    "--core" => cores.push(
                        fs::canonicalize(flags.next().ok_or_else(|| usage.clone())?).map_err(io)?,
                    ),
                    _ => return Err(usage),
                }
            }
            if strict {
                let c = commands::coverage(&program, &cores)?;
                if ensure && (c["total"] == 0 || c["ensures"] != c["total"]) {
                    return Err(
                        json!({"code":"E348","message":"选定范围内每个函数都需要已验证的 ensures","coverage":c}),
                    );
                }
                if c["total"] == 0 || c["total"] != c["covered"] {
                    return Err(
                        json!({"code":"E340","message":"严格构建要求选定范围内每个函数都有已验证契约，或使用 --core 选择业务模块","coverage":c}),
                    );
                }
            } else if !cores.is_empty() {
                return Err(usage);
            }
            build(Path::new(&a[2]), program, full, &session, compare)?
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
