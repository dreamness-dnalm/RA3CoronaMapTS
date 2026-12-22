use super::*;
use corona::baseline::{Snapshot, diff, record};
use std::io::Write;

fn io(e: std::io::Error) -> Value {
    json!({"code":"E343","message":e.to_string()})
}
fn invalid() -> Value {
    json!({"code":"E343","message":"基线不存在、格式无效或版本不兼容，请检查 ra3ts.proofs.json"})
}
pub fn run(args: &[String], session: &CompilerSession) -> Result<(), Value> {
    let mode = args[0].as_str();
    let update = args.iter().any(|s| s == "--update");
    let paths: Vec<_> = args[1..].iter().filter(|s| *s != "--update").collect();
    if paths.len() > 1
        || paths.iter().any(|s| s.starts_with("--"))
        || update && mode != "--baseline"
    {
        return Err(
            json!({"code":"E343","message":"prove --baseline [DIR] [--update] | --diff [DIR] | --locked [DIR] | --history [DIR]"}),
        );
    }
    let root = Path::new(paths.first().map_or(".", |s| s.as_str()));
    let path = root.join("ra3ts.proofs.json");
    let create = mode == "--baseline" && !update;
    if create && path.try_exists().map_err(io)? {
        return Err(
            json!({"code":"E343","message":"已存在基线。先执行 --diff 审核，再显式使用 --baseline --update"}),
        );
    }
    let context = session.provenance();
    let mut previous = Value::Null;
    let mut history = vec![];
    let old: Snapshot = if create {
        Snapshot::new()
    } else {
        let mut v: Value =
            serde_json::from_slice(&fs::read(&path).map_err(io)?).map_err(|_| invalid())?;
        if v["format"] != 1 {
            return Err(invalid());
        }
        previous = v["context"].take();
        history = serde_json::from_value(v["history"].take()).map_err(|_| invalid())?;
        let old: Snapshot = serde_json::from_value(v["items"].take()).map_err(|_| invalid())?;
        if old.is_empty()
            || old.values().any(|x| {
                !x["protected"].is_boolean() || !x["name"].is_string() || !x["body"].is_string()
            })
        {
            return Err(invalid());
        }
        old
    };
    if mode == "--history" {
        println!("{}", json!({"history":history}));
        return Ok(());
    }
    let mut files = vec![];
    commands::collect(root, &mut files).map_err(io)?;
    files.sort();
    let mut now = Snapshot::new();
    let mut errors = vec![];
    let mut proofs = 0;
    for f in &files {
        let name = f
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let src = fs::read_to_string(f).map_err(io)?;
        record(&name, src.trim_start_matches('\u{feff}'), &mut now);
        match checked(session, f) {
            Ok(p) => proofs += p.cases + p.checks.len(),
            Err(e) => errors.push(json!({"entry":name,"error":e})),
        }
    }
    let mut r = diff(&old, &now);
    let changed = !create && previous != context;
    r["contextChanged"] = json!(changed);
    r["previousContext"] = previous.clone();
    r["context"] = context.clone();
    if changed {
        r["blocked"] = json!(true);
        let mut impacted = std::collections::BTreeSet::new();
        for entries in [&old, &now] {
            for (id, v) in entries {
                if v["protected"] == true {
                    impacted.insert(id);
                }
            }
        }
        r["impacted"] = json!(impacted);
    }
    r["files"] = json!(files.len());
    r["errors"] = json!(errors);
    r["baseline"] = json!(path);
    let failed =
        !errors.is_empty() || files.is_empty() || mode == "--locked" && r["blocked"] == true;
    if failed || matches!(mode, "--locked" | "--baseline") && proofs == 0 {
        r["code"] = json!("E344");
        r["ok"] = json!(false);
        r["message"] = json!(if !errors.is_empty() {
            "当前验证失败"
        } else if changed && mode == "--locked" {
            "地图上下文已变更，请审核 --diff，重新验证后显式执行 --baseline --update"
        } else if proofs == 0 {
            "没有可验证的证明"
        } else {
            "基线保护阻止了变更，请审核 changes"
        });
        return Err(r);
    }
    if mode == "--baseline" {
        let changes:Vec<_>=r["changes"].as_array().unwrap().iter().map(|c|json!({"id":c["id"],"status":c["status"],"blocked":c["blocked"],"previousRequirements":c["before"]["requirements"],"requirements":c["after"]["requirements"]})).collect();
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        history.push(json!({"context":context,"previousContext":previous,"revision":history.len()+1,"unixSeconds":time,"version":env!("CARGO_PKG_VERSION"),"changes":changes,"impacted":r["impacted"]}));
        let bytes = serde_json::to_vec_pretty(
            &json!({"format":1,"context":context,"history":history,"items":now}),
        )
        .unwrap();
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut output = fs::File::create_new(&tmp).map_err(io)?;
        output.write_all(&bytes).map_err(io)?;
        output.sync_all().map_err(io)?;
        drop(output);
        if create {
            fs::hard_link(&tmp, &path).map_err(io)?;
            fs::remove_file(tmp).map_err(io)?;
        } else {
            fs::rename(tmp, &path).map_err(io)?;
        }
        r["revision"] = json!(history.len());
        r["changes"] = json!(changes);
    }
    r["ok"] = json!(true);
    println!("{r}");
    Ok(())
}
