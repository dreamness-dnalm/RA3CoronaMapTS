use super::*;
use corona::context::{KINDS, ProjectContext, invalid, read};
use std::path::PathBuf;

pub fn option(a: &mut Vec<String>, key: &str) -> Result<Option<PathBuf>, Value> {
    let Some(i) = a.iter().position(|s| s == key) else {
        return Ok(None);
    };
    if i + 1 >= a.len() || a[i + 1].starts_with("--") || a[i + 2..].iter().any(|s| s == key) {
        return Err(invalid(format!("{key} 需要一个路径")));
    }
    a.remove(i);
    Ok(Some(a.remove(i).into()))
}
fn map_root(dir: &Path) -> Result<bool, Value> {
    for item in fs::read_dir(dir).map_err(invalid)? {
        let path = item.map_err(invalid)?.path();
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("ra3msln"))
            && path.is_file()
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn map_project(file: &Path) -> Result<bool, Value> {
    let file = std::path::absolute(file).map_err(invalid)?;
    let Some(base) = file.parent() else {
        return Ok(false);
    };
    Ok(base
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("ra3ts"))
        && file
            .file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case("ra3ts.json"))
        && map_root(base.parent().unwrap())?)
}

fn discover() -> Result<Option<(PathBuf, Value)>, Value> {
    let root = PathBuf::from("ra3ts.json");
    let file = if map_root(Path::new("."))? {
        PathBuf::from("ra3ts/ra3ts.json")
    } else {
        root
    };
    if file.is_file() {
        return Ok(Some((file.clone(), read(&file)?)));
    }
    if map_project(&file)? {
        return Ok(Some((file, json!({"schemaVersion":1}))));
    }
    Ok(None)
}

pub fn clean_dir(a: &mut Vec<String>, usage: &Value) -> Result<PathBuf, Value> {
    let project = option(a, "--project")?;
    if project.is_none() && a.len() == 2 && !a[1].starts_with("--") {
        return Ok(PathBuf::from(&a[1]));
    }
    if a.len() != 1 {
        return Err(usage.clone());
    }
    let (file, cfg) = match project {
        Some(file) => (file.clone(), read(&file)?),
        None => discover()?.ok_or_else(|| usage.clone())?,
    };
    if cfg["schemaVersion"] != 1 {
        return Err(invalid("ra3ts.json 需要 schemaVersion 1"));
    }
    let out = if map_project(&file)? {
        "compiled"
    } else {
        cfg["outDir"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| invalid("请指定 outDir"))?
    };
    Ok(file.parent().unwrap().join(out))
}

pub fn load_config(
    a: &mut Vec<String>,
    settings: &mut Value,
) -> Result<Option<CompilerSession>, Value> {
    let explicit = option(a, "--context")?;
    let project = option(a, "--project")?;
    if a.is_empty() {
        return Err(invalid("请提供命令"));
    }
    if a[0] == "dependencies"
        && let Some(i) = a.iter().position(|s| s == "--json")
    {
        a.remove(i);
    }
    let mut path = explicit;
    let mut cfg = json!({});
    let project = match project {
        Some(file) => Some((file.clone(), read(&file)?)),
        None => discover()?,
    };
    if let Some((file, config)) = project {
        cfg = config;
        if let Some(lock) = cfg.get("toolVersions") {
            if !lock.as_object().is_some_and(|m| {
                m.iter().all(|(k, v)| {
                    matches!(k.as_str(), "ra3ts" | "ra3vm")
                        && v.as_str().is_some_and(|s| !s.is_empty())
                })
            }) {
                return Err(invalid("toolVersions 只接受 ra3ts、ra3vm 版本字符串"));
            }
            if lock
                .get("ra3ts")
                .is_some_and(|v| v != env!("CARGO_PKG_VERSION"))
            {
                return Err(invalid(format!(
                    "项目锁定 ra3ts {}，当前 {}",
                    lock["ra3ts"],
                    env!("CARGO_PKG_VERSION")
                )));
            }
        }
        if cfg["schemaVersion"] != 1 {
            return Err(invalid("ra3ts.json 需要 schemaVersion 1"));
        }
        let base = file.parent().unwrap_or(Path::new("."));
        cfg["base"] = json!(base);
        let superwb = map_project(&file)?;
        if superwb {
            cfg["entry"] = json!("src/main.ts");
            cfg["outDir"] = json!("compiled");
            if cfg.get("context").is_some() || base.join("context.json").is_file() {
                cfg["context"] = json!("context.json");
            }
        }
        for k in ["entry", "outDir", "context"] {
            if let Some(v) = cfg.get(k) {
                let s = v
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| invalid(format!("{k} 需要路径")))?;
                cfg[k] = json!(base.join(s));
            }
        }
        if path.is_none() {
            path = cfg["context"].as_str().map(PathBuf::from)
        }
        let cmd = a[0].clone();
        if cmd == "prove"
            && matches!(
                a.get(1).map(String::as_str),
                Some("--all" | "--baseline" | "--locked" | "--history" | "--diff")
            )
            && (superwb || !base.as_os_str().is_empty())
        {
            if superwb && a.get(2).is_some_and(|dir| dir == ".") {
                a.remove(2);
            }
            if a[2..].iter().all(|v| v == "--update") {
                let scope = if superwb {
                    base.join("src")
                } else {
                    base.to_owned()
                };
                a.insert(2, scope.to_string_lossy().into_owned());
            }
        }
        if matches!(
            cmd.as_str(),
            "dependencies" | "check" | "build" | "run" | "verify" | "coverage" | "prove"
        ) && (a.len() == 1 || cmd == "build" && a[1].starts_with("--"))
        {
            let entry = cfg["entry"]
                .as_str()
                .ok_or_else(|| invalid("请指定 entry"))?;
            a.insert(1, entry.into());
        }
        if cmd == "build" && (a.len() == 2 || a[2].starts_with("--")) {
            a.insert(
                2,
                cfg["outDir"]
                    .as_str()
                    .ok_or_else(|| invalid("请指定 outDir"))?
                    .into(),
            );
        }
        if let Some(proof) = cfg.get("proof") {
            if !proof.is_object() || proof.get("strict").is_some_and(|s| !s.is_boolean()) {
                return Err(invalid("proof.strict 需要布尔值"));
            }
            if cmd == "build" && proof["strict"] == true {
                a.push("--strict-proof".into());
                if let Some(core) = proof.get("core") {
                    for item in core
                        .as_array()
                        .ok_or_else(|| invalid("proof.core 需要数组"))?
                    {
                        a.push("--core".into());
                        a.push(
                            base.join(item.as_str().ok_or_else(|| invalid("core 需要路径"))?)
                                .to_string_lossy()
                                .into_owned(),
                        );
                    }
                }
            }
        }
    }
    cfg["context"] = json!(path);
    *settings = cfg.clone();
    let Some(path) = path else {
        if a[0] == "context" || cfg.get("validation").is_some() {
            return Err(invalid("请指定 --context FILE 或配置 context"));
        }
        return Ok(Some(CompilerSession::default()));
    };
    let mut ctx = ProjectContext::from_json(read(&path)?)?;
    if let Some(v) = cfg.get("validation") {
        ctx = ctx.validation(v)?;
    }
    if a[0] != "context" {
        return Ok(Some(CompilerSession::new(ctx)));
    }
    if a.last().is_some_and(|s| s == "--json") {
        a.pop();
    }
    let mut result = json!({"snapshot":ctx.snapshot()});
    match &a[1..] {
        [op] if matches!(op.as_str(), "info" | "validate") => {
            for (k, _) in KINDS {
                if let Some(group) = ctx.catalog(k) {
                    result[k] = json!({"complete":group["complete"],"count":group["items"].as_array().unwrap().len()});
                }
            }
            result["valid"] = json!(true);
        }
        [op, k] if op == "list" => {
            result = ctx
                .catalog(k)
                .ok_or_else(|| invalid("没有该资源目录"))?
                .clone()
        }
        [op, k, q] if matches!(op.as_str(), "search" | "describe") => {
            let group = ctx.catalog(k).ok_or_else(|| invalid("没有该资源目录"))?;
            let values = group["items"].as_array().unwrap();
            if op == "describe" {
                result = values
                    .iter()
                    .find(|v| v["symbol"] == *q)
                    .ok_or_else(|| invalid("未找到该 symbol"))?
                    .clone();
            } else {
                let needle = q.to_lowercase();
                result["items"] = json!(
                    values
                        .iter()
                        .filter(|v| ["id", "value", "displayName", "symbol"]
                            .iter()
                            .any(|key| v[key]
                                .as_str()
                                .is_some_and(|s| s.to_lowercase().contains(&needle))))
                        .collect::<Vec<_>>()
                );
                result["complete"] = group["complete"].clone();
            }
        }
        _ => {
            return Err(invalid(
                "context info | validate | list KIND | search KIND TEXT | describe KIND SYMBOL",
            ));
        }
    }
    println!("{result}");
    Ok(None)
}
