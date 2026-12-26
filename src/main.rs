mod agent;
mod agent_debug;
mod artifacts;
mod commands;
mod evidence;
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
    mode: artifacts::Mode,
    debug: bool,
) -> Result<(), Value> {
    let (files, info) = assemble_mode(p, full, session, debug)?;
    artifacts::apply(dir, files, mode)?;
    if mode == artifacts::Mode::Check {
        println!(
            "{}",
            json!({"ok":true,"current":true,"context":session.provenance(),"manifestSha256":info["manifestSha256"]})
        );
    }
    Ok(())
}
fn assemble(
    p: corona::Program,
    full: bool,
    session: &CompilerSession,
) -> Result<(artifacts::Files, Value), Value> {
    assemble_mode(p, full, session, false)
}
fn assemble_mode(
    mut p: corona::Program,
    full: bool,
    session: &CompilerSession,
    debug: bool,
) -> Result<(artifacts::Files, Value), Value> {
    let mut info = json!({"format":1,"version":env!("CARGO_PKG_VERSION"),"context":session.provenance(),"sources":p.sources,"verification":commands::report(&p),"warnings":p.warnings,"fullStdlib":full,"enumOptimization":p.enum_stats.json()});
    let io = |e: std::io::Error| json!({"code":"E001","message":e.to_string()});
    let mut files = artifacts::Files::new();
    let mut emit = |path: &str, bytes: &[u8]| {
        files.insert(path.into(), bytes.to_vec());
    };
    if debug {
        info["debug"] = agent_debug::instrument(&mut p, &info);
    }
    let mut hashes = json!({});
    for (file, code) in [("init.lua", &p.init), ("frame.lua", &p.frame)] {
        if !code.is_empty() {
            hashes[file] = json!(corona::digest(code.as_bytes()));
        }
    }
    let mut map = json!({"format":1,"scripts":hashes,"locations":p.locations});
    if debug {
        map["buildId"] = info["debug"]["buildId"].clone();
    }
    let mapping = serde_json::to_vec_pretty(&map).unwrap();
    info["sourceMapSha256"] = json!(corona::digest(&mapping));
    emit("source-map.json", &mapping);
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
        emit(path, data.as_bytes());
        steps.push(
            json!({"path":path,"enabled":phase!="disabled","runOnce":phase!="frame","interval":1}),
        );
    }
    for (file, once, s) in [("init.lua", true, p.init), ("frame.lua", false, p.frame)] {
        if !s.is_empty() {
            let file = format!("main/{file}");
            emit(&file, s.as_bytes());
            steps.push(json!({"path":file,"enabled":true,"runOnce":once,"interval":1}));
        }
    }
    emit("LICENSE.stdlib", include_bytes!("../stdlib/LICENSE"));
    let manifest = serde_json::to_vec_pretty(&steps)
        .map_err(|e| json!({"code":"E001","message":e.to_string()}))?;
    emit("manifest.json", &manifest);
    info["manifestSha256"] = json!(corona::digest(&manifest));
    emit(
        "build-info.json",
        &serde_json::to_vec_pretty(&info)
            .map_err(|e| json!({"code":"E001","message":e.to_string()}))?,
    );
    Ok((files, info))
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
    let usage = json!({"usage":"ra3ts [command] [--project FILE] [--context FILE] | evidence create DIR [--build-info FILE] [--source-map FILE] [--verify FILE] [--diagnose FILE] [--compare FILE] | evidence check DIR [--json] | agent workflow list|show ID | agent summary|context|references|search|explain|inspect|validate|verify | lint [FILE] [--strict] | resource list|get|search|describe|info|schema|validate [--resource-provider pipe://NAME | --mod-snapshot FILE] [--record-resources FILE] | recipe list|search|show | diagnose [DIR] LOG [--observations] [--json] | logs DIR LOG | locate DIR LUA LINE | capabilities --json | dependencies [FILE] [--json] | context info|validate|list|search|describe | --version | check FILE | prove FILE | prove --all [DIR] | prove --baseline|--diff|--locked|--history [DIR] [--update] | coverage FILE | verify FILE [FRAMES] | clean DIR | clean --project FILE | build FILE DIR [--check-build|--clean] [--full-stdlib] [--debug] [--strict-proof|--strict-ensures [--core PATH]...] | run FILE [FRAMES] [--engine builtin|ra3vm] [--scenario FILE | --frames N] | api [FILTER] [--json] | source NAME [--lua] | describe NAME [--json] | stdlib [--export DIR]"});
    if a.first().is_some_and(|cmd| cmd == "evidence") {
        println!("{}", evidence::run(&a[1..])?);
        return Ok(());
    }
    if a.first().is_some_and(|cmd| cmd == "diagnose") {
        println!("{}", agent_debug::diagnose(&a, &usage)?);
        return Ok(());
    }
    if matches!(
        a.first().map(String::as_str),
        Some("agent" | "resource" | "lint" | "recipe")
    ) {
        return agent::run(a);
    }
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
            json!({"version":env!("CARGO_PKG_VERSION"),"evidenceSchemaVersions":[1],"contextSchemaVersions":[1],"resourceSchemaVersions":[1],"resourceProvider":{"protocolVersion":1,"fields":agent::provider::FIELDS},"features":{"evidence":true,"agent":true,"agentVerify":true,"agentVerifyMapIr":true,"agentReferences":true,"agentWorkflow":true,"agentSummary":true,"lint":true,"resource":true,"recipe":true,"projectContext":true,"mapFacts":true,"checkBuild":true,"clean":true,"dependencies":true,"resourceFacts":true,"sourceMap":true,"logs":true,"diagnose":true,"offlineLuaLogs":true,"observations":true,"debugBuild":true,"apiEffects":true,"strictEnsures":true,"bundledVm":true,"vmSupport":true,"toolVersions":true}})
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
    if a[0] == "clean" {
        let dir = project_cli::clean_dir(&mut a, &usage)?;
        artifacts::apply(&dir, artifacts::Files::new(), artifacts::Mode::Clean)?;
        println!("{}", json!({"ok":true,"outDir":dir}));
        return Ok(());
    }
    let mut cfg = Value::Null;
    let vm = if a[0] == "run" {
        let engine = project_cli::option(&mut a, "--engine")?;
        match engine.as_deref().and_then(Path::to_str) {
            Some("ra3vm") => {
                let scenario = project_cli::option(&mut a, "--scenario")?;
                let frames = project_cli::option(&mut a, "--frames")?;
                Some((scenario, frames, agent::provider::Options::parse(&mut a)?))
            }
            None | Some("builtin") => None,
            _ => return Err(usage),
        }
    } else {
        None
    };
    let Some(session) = project_cli::load_config(&mut a, &mut cfg)? else {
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
            let mut mode = artifacts::Mode::Build;
            let mut debug = false;
            let (mut full, mut strict) = (false, false);
            let mut cores = vec![];
            while let Some(flag) = flags.next() {
                match flag.as_str() {
                    "--check-build" if mode == artifacts::Mode::Build => {
                        mode = artifacts::Mode::Check
                    }
                    "--clean" if mode == artifacts::Mode::Build => mode = artifacts::Mode::Clean,
                    "--full-stdlib" => full = true,
                    "--debug" => debug = true,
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
            build(Path::new(&a[2]), program, full, &session, mode, debug)?
        }
        "run" if a.len() <= 3 && vm.is_some() => {
            let (scenario, frames, resources) = vm.unwrap();
            if (frames.is_some() && a.len() == 3)
                || (scenario.is_some() && (frames.is_some() || a.len() == 3))
            {
                return Err(usage);
            }
            let n = frames
                .as_deref()
                .and_then(Path::to_str)
                .or_else(|| a.get(2).map(String::as_str))
                .unwrap_or("1")
                .parse()
                .map_err(|_| usage.clone())?;
            let mut rows = vec![];
            let refs = program.map_refs.clone();
            let mut report = agent::simulation::External::bundled(scenario, n)
                .with_resources(resources)
                .with_config(&cfg)
                .run(assemble(program, false, &session)?.0, &mut rows, &refs)?;
            report["diagnostics"] = json!(rows);
            if report["status"] != "passed" {
                return Err(report);
            }
            println!("{report}");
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
