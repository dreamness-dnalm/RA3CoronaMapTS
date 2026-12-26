//! Read-only assistant commands. Only build writes deployable files.
use super::*;
use corona::inspect::{self, RECIPES};
use std::path::PathBuf;
mod catalog;
pub(crate) mod provider;
mod review;
mod workflow;
pub(crate) mod simulation;
use catalog::Catalog;

fn usage() -> Value {
    json!({"code":"AG001","message":"agent workflow list | workflow show ID | summary [FILE] | context [FILE] | search TEXT | explain API_OR_CODE | inspect FILE | references FILE | validate FILE [--frames N | --bundled-vm [--scenario FILE | --frames N] | --ra3vm EXE --scenario FILE] [--strict] | verify --project FILE [--map-ir FILE] --scenario FILE [--scenario FILE ...] [--ra3vm EXE] [--strict] | lint FILE [--strict] | resource get [things] ID [--resource-provider pipe://NAME | --mod-snapshot FILE] [--fields A,B] [--record-resources FILE] | list [KIND] | search [KIND] TEXT | describe [KIND] ID | validate [FILE] | recipe list | search TEXT | show ID","suggestion":"支持 --json、--project FILE、--context FILE、--resources FILE。外部模拟无沙箱，仅使用可信输入"})
}
fn contains(v: &Value, q: &str) -> bool {
    match v {
        Value::String(s) => s.to_lowercase().contains(q),
        Value::Array(a) => a.iter().any(|x| contains(x, q)),
        Value::Object(o) => o.values().any(|x| contains(x, q)),
        _ => false,
    }
}
fn diagnostic(mut v: Value, code: &str, severity: &str, msg: &str, tip: &str) -> Value {
    v["code"] = json!(code);
    v["severity"] = json!(severity);
    v["message"] = json!(msg);
    v["suggestion"] = json!(tip);
    v
}
fn enrich(mut v: Value) -> Value {
    if v.get("severity").is_none() {
        v["severity"] = json!("error")
    }
    if v.get("suggestion").is_none() {
        v["suggestion"] = json!(
            advice(v["code"].as_str().unwrap_or(""))
                .unwrap_or("核对报错位置和输入文件，修复后重新执行检查")
        );
    }
    v
}
fn advice(code: &str) -> Option<&'static str> {
    Some(match code {
        "E203" | "CTX105" | "RES102" => {
            "按 describe 的参数顺序传入对应类型，勿强制转换不同资源枚举"
        }
        "E210" | "E403" => "用 agent search 查找名称，再用 describe 核对签名和版本",
        "E301" => "把宿主调用移到普通函数，向纯函数传入已读取的状态",
        "E501" | "E502" => "检查对应帧的断言和模拟器支持范围，使用 logs 或 locate 排查实机报错",
        "CTX101" | "CTX102" | "RES101" => "核对最新地图目录和运行时值，不要按近似名称自动替换",
        "CTX103" | "RES103" => "目录不完整或引用为动态值，请补充导出或实机记录",
        "L101" => "把订阅和周期任务移到初始化，保存句柄并按生命周期取消",
        "L102" => "移除手动派发，由标准库每帧处理队列",
        "L103" => "加一次性标志、冷却或状态边沿判断，避免每帧重复副作用",
        "L104" => "把界面创建移到初始化，数据变化时才更新显示",
        "L105" => "确认随机调用在所有客户端按相同顺序执行，必要时缓存抽样结果",
        "L106" => "循环外汇总事件，限制每帧投递数量并检查回调反馈",
        "L107" => {
            "需要引擎事件时，在初始化订阅后调用 EventSys.take_over_engine_event(对应事件, true)，先核对已有接管者"
        }
        "L108" => "为同名事件回发增加终止条件或独立事件类型，验证后续帧不再持续入队",
        c if c.starts_with("E3") => "检查证明前提和反例，缩小证明范围，保留业务约束",
        _ => return None,
    })
}
fn recipes(q: &str) -> Vec<&'static Value> {
    let q = q.to_lowercase();
    RECIPES.iter().filter(|v| contains(v, &q)).collect()
}
pub fn run(mut a: Vec<String>) -> Result<(), Value> {
    let compact = a.iter().any(|x| x == "--json");
    a.retain(|x| x != "--json");
    let validate = a.first().is_some_and(|v| v == "agent")
        && a.get(1)
            .is_some_and(|v| matches!(v.as_str(), "validate" | "verify"));
    let result = dispatch(a).map_err(|e| {
        let d = enrich(e);
        if validate { review::failure(d) } else { d }
    })?;
    if result["ok"] == false {
        return Err(result);
    }
    if compact {
        println!("{result}")
    } else {
        println!("{result:#}")
    }
    Ok(())
}
fn dispatch(mut a: Vec<String>) -> Result<Value, Value> {
    let family = a.remove(0);
    let op = if family == "lint" {
        "lint".to_string()
    } else if a.is_empty() {
        return Err(usage());
    } else {
        a.remove(0)
    };
    if family == "agent" && op == "workflow" {
        return workflow::query(&a);
    }
    if family == "recipe" {
        return match (op.as_str(),a.as_slice()){
            ("list",[])=>Ok(json!({"items":*RECIPES})),
            ("search",[q])=>Ok(json!({"items":recipes(q)})),
            ("show",[id])=>RECIPES.iter().find(|v|v["id"]==*id).cloned().ok_or_else(||json!({"code":"AG002","message":"未找到配方","suggestion":"请用 recipe list 查看配方 ID"})),
            _=>Err(usage())
        };
    }
    if family == "agent" && op == "explain" {
        let [name] = a.as_slice() else {
            return Err(usage());
        };
        if let Some(s) = advice(name) {
            return Ok(json!({"code":name,"suggestion":s}));
        }
        return inspect::describe(name);
    }
    let strict = if matches!(op.as_str(), "lint" | "validate" | "verify")
        && family != "resource"
        && let Some(i) = a.iter().position(|v| v == "--strict")
    {
        a.remove(i);
        true
    } else {
        false
    };
    let verify = family == "agent" && op == "verify";
    let mut scenarios = Vec::new();
    if verify {
        while let Some(i) = a.iter().position(|s| s == "--scenario") {
            a.remove(i);
            if a.get(i).is_none_or(|s| s.is_empty() || s.starts_with("--")) {
                return Err(usage());
            }
            scenarios.push(PathBuf::from(a.remove(i)));
        }
        if scenarios.is_empty()
            || !a.iter().any(|s| s == "--project")
            || scenarios.len() > 1 && a.iter().any(|s| s == "--record-resources")
        {
            return Err(usage());
        }
    }
    let frames = if family == "agent" && op == "validate" {
        project_cli::option(&mut a, "--frames")?
            .map(|p| p.to_string_lossy().parse::<usize>().map_err(|_| usage()))
            .transpose()?
    } else {
        None
    };
    let external = if verify {
        let exe = project_cli::option(&mut a, "--ra3vm")?;
        if exe.is_none()
            && let Some(i) = a.iter().position(|s| s == "--bundled-vm")
        {
            a.remove(i);
        }
        let map = project_cli::option(&mut a, "--map-ir")?;
        Some(simulation::External::bundled(None, 0).with_exe(exe).with_map(map)?)
    } else if family == "agent" && op == "validate" {
        let bundled = a
            .iter()
            .position(|s| s == "--bundled-vm")
            .map(|i| a.remove(i))
            .is_some();
        match (
            project_cli::option(&mut a, "--ra3vm")?,
            project_cli::option(&mut a, "--scenario")?,
        ) {
            (None, scenario) if bundled && (scenario.is_none() || frames.is_none()) => {
                Some(simulation::External::bundled(scenario, frames.unwrap_or(1)))
            }
            (None, None) => None,
            (Some(exe), Some(scenario)) if !bundled && frames.is_none() => {
                Some(simulation::External::explicit(exe, scenario))
            }
            _ => {
                return Err(
                    json!({"code":"AG003","message":"选用 --bundled-vm 或 --ra3vm EXE --scenario FILE，场景决定帧数，请勿附加 --frames","suggestion":"外部进程没有沙箱，仅使用可信程序、脚本和场景"}),
                );
            }
        }
    } else {
        None
    };
    let mut explicit = project_cli::option(&mut a, "--resources")?;
    let options = provider::Options::parse(&mut a)?;
    a.insert(0, "assistant".into());
    let mut cfg = Value::Null;
    let session = project_cli::load_config(&mut a, &mut cfg)?.unwrap();
    let external = external.map(|vm| vm.with_config(&cfg).with_resources(options.clone()));
    a.remove(0);
    if options.active() {
        match (family.as_str(), op.as_str()) {
            ("resource", "get" | "describe" | "search" | "info" | "schema")
                if explicit.is_none() =>
            {
                return options.command(&op, &mut a);
            }
            ("agent", "context" | "inspect" | "validate" | "verify") => {}
            _ => return Err(usage()),
        }
    }
    if verify && !a.is_empty() || a.iter().any(|s| s.starts_with("--")) {
        return Err(usage());
    }
    if family == "resource"
        && op == "validate"
        && a.len() == 1
        && a[0].ends_with(".json")
        && explicit.is_none()
    {
        explicit = Some(a.remove(0).into());
        let catalog = Catalog::load(&session, &cfg, explicit, None)?;
        return Ok(json!({"ok":true,"catalog":catalog.summary(),"scope":"catalog"}));
    }
    let entry = if matches!(
        op.as_str(),
        "context" | "summary" | "inspect" | "references" | "validate" | "verify" | "lint"
    ) {
        a.first()
            .map(String::as_str)
            .or_else(|| cfg["entry"].as_str())
    } else {
        None
    };
    let catalog = Catalog::load(&session, &cfg, explicit, entry)?;
    let mut context = json!({"version":env!("CARGO_PKG_VERSION"),"entry":entry,"project":cfg,"context":session.provenance(),"resources":catalog.summary(),"recipeCount":RECIPES.len(),"runtime":"unverified"});
    if family == "agent"
        && matches!(op.as_str(), "context" | "summary" | "inspect")
        && let Some(dir) = cfg["outDir"].as_str()
    {
        let manifest = Path::new(dir).join("manifest.json");
        context["manifest"] =
            json!({"path":manifest,"exists":manifest.is_file(),"current":"unchecked"});
        if let Ok(bytes) = fs::read(&manifest) {
            context["manifest"]["sha256"] = json!(corona::digest(&bytes));
            context["manifest"]["steps"] = json!(
                serde_json::from_slice::<Vec<Value>>(&bytes)
                    .ok()
                    .map(|v| v.len())
            );
        }
    }
    match (family.as_str(), op.as_str(), a.as_slice()) {
        ("agent", "references", [] | [_]) => {
            let program = session.compile_file(entry.ok_or_else(usage)?)?;
            let (references, dynamic): (Vec<_>, Vec<_>) = program
                .map_refs
                .into_iter()
                .map(|mut row| {
                    let value = row.as_object_mut().unwrap().remove("value").unwrap();
                    row["name"] = value;
                    row
                })
                .partition(|row| row["name"].is_string());
            Ok(json!({"references":references,"dynamic":dynamic}))
        }
        ("agent", "summary", [] | [_]) => Ok(workflow::summary(&context)),
        ("agent", "context", [] | [_]) => {
            if options.active() {
                let p = entry.map(|file| session.compile_file(file)).transpose()?;
                context["modResources"] = options.facts(p.as_ref(), false)?;
            }
            Ok(context)
        }
        ("agent", "search", [q]) => Ok(
            json!({"items":inspect::api(q)["items"],"recipes":recipes(q),"resources":catalog.query("search",&a)?["items"]}),
        ),
        ("resource", "search" | "list" | "describe" | "get", _) => {
            catalog.query(if op == "get" { "describe" } else { &op }, &a)
        }
        ("resource", "validate", []) if entry.is_none() => {
            Ok(json!({"ok":true,"catalog":catalog.summary(),"scope":"catalog"}))
        }
        ("agent", "verify", [])
        | ("agent", "validate" | "inspect", [] | [_])
        | ("lint", "lint", [] | [_])
        | ("resource", "validate", [] | [_]) => {
            let file = entry.ok_or_else(usage)?;
            let p = session.compile_file(file)?;
            if options.active() {
                context["modResources"] = options.facts(Some(&p), external.is_some())?;
            }
            review::report(
                &session,
                p,
                &catalog,
                context,
                if family == "resource" {
                    "resource"
                } else if verify {
                    "validate"
                } else {
                    &op
                },
                strict,
                external.map_or(simulation::Engine::Builtin(frames.unwrap_or(1)), |vm| {
                    if verify {
                        simulation::Engine::Suite(vm, scenarios)
                    } else {
                        simulation::Engine::External(vm)
                    }
                }),
            )
        }
        _ => Err(usage()),
    }
}
