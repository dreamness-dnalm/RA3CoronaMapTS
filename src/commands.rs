use super::*;
use corona::Program;
use std::path::PathBuf;

pub fn report(p: &Program) -> Value {
    let n: u64 = p
        .checks
        .iter()
        .filter_map(|v| v["obligations"].as_u64())
        .sum();
    let t = p
        .checks
        .iter()
        .filter(|v| v.get("property").is_some())
        .count();
    json!({"ok":true,"runtimeChecks":p.runtime_checks,"apiCalls":p.effects,"facts":p.facts,"proofCases":p.cases,"solverChecks":n,"temporalProperties":t,"verification":p.checks})
}
pub fn coverage(p: &Program, cores: &[PathBuf]) -> Result<Value, Value> {
    let mut rows = Vec::new();
    for core in cores {
        if !p
            .functions
            .values()
            .any(|f| Path::new(f["file"].as_str().unwrap()).starts_with(core))
        {
            return Err(
                json!({"code":"E341","file":core,"message":"指定范围没有可检查的函数，请确认入口已导入该模块"}),
            );
        }
    }
    for f in p.functions.values() {
        if cores.is_empty()
            || cores
                .iter()
                .any(|c| Path::new(f["file"].as_str().unwrap()).starts_with(c))
        {
            rows.push(f);
        }
    }
    let total = rows.len();
    let covered = rows.iter().filter(|f| f["covered"] == true).count();
    let percent = if total == 0 {
        None
    } else {
        Some(covered as f64 * 100.0 / total as f64)
    };
    let count = |k: &str| rows.iter().filter(|f| f[k] == true).count();
    Ok(
        json!({"requires":count("requires"),"ensures":count("ensures"),"invariant":count("invariant"),"total":total,"covered":covered,"percent":percent,"functions":rows}),
    )
}
pub fn collect(dir: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for item in fs::read_dir(dir)? {
        let item = item?;
        let ty = item.file_type()?;
        let path = item.path();
        if ty.is_dir()
            && !matches!(
                item.file_name().to_str(),
                Some("target" | "node_modules" | "dist" | "out" | "stdlib" | "vendor")
            )
            && !item.file_name().to_string_lossy().starts_with('.')
        {
            collect(&path, files)?;
        }
        if ty.is_file()
            && path.extension().is_some_and(|s| s == "ts")
            && !path.to_string_lossy().ends_with(".d.ts")
        {
            files.push(path);
        }
    }
    Ok(())
}
pub fn all(root: &Path, session: &CompilerSession) -> Result<(), Value> {
    let mut files = vec![];
    collect(root, &mut files)
        .map_err(|e| json!({"code":"E001","file":root,"message":e.to_string()}))?;
    files.sort();
    if files.is_empty() {
        return Err(json!({"code":"E342","file":root,"message":"未找到 .ts 文件"}));
    }
    let mut reports = vec![];
    let mut errors = vec![];
    for path in files {
        match checked(session, &path) {
            Ok(p) => {
                let mut r = report(&p);
                r["entry"] = json!(path);
                reports.push(r);
            }
            Err(e) => errors.push(json!({"entry":path,"error":e})),
        }
    }
    let r = json!({"ok":errors.is_empty(),"entries":reports,"errors":errors});
    if errors.is_empty() {
        println!("{r}");
        Ok(())
    } else {
        Err(r)
    }
}

pub fn print_description(v: &Value) {
    if let Some(description) = v["description"].as_str() {
        println!("{description}");
        for key in ["effects", "execution", "verification", "recipes"] {
            println!("{key} {}", v[key]);
        }
    }
    println!("{}", v["name"].as_str().unwrap());
    if let Some(file) = v["file"].as_str() {
        println!("{} -> {}", file, v["luaPath"].as_str().unwrap());
    }
    if let Some(doc) = v["documentation"].as_str() {
        println!("{doc}");
    }
    for item in v["items"].as_array().unwrap() {
        let name = item["name"].as_str().unwrap();
        if item["effects"].is_array() {
            println!("  {name} effects {}", item["effects"]);
        }
        if let Some(signature) = item["declaration"].as_str() {
            println!("{name}  {signature}");
            if let Some(doc) = item["documentation"].as_str()
                && item["name"] != v["name"]
            {
                println!("  {doc}");
            }
        } else {
            println!("{}  {}", name, item["type"].as_str().unwrap_or("enum"));
        }
    }
    for r in v["resourceParameters"].as_array().unwrap() {
        println!("{} 参数 {}  {}", r["function"], r["index"], r["kind"]);
    }
    for b in v["bounds"].as_array().unwrap() {
        let target = b["target"].as_str().unwrap();
        let label = if target == "result" {
            "返回值（引擎假设）".to_string()
        } else {
            format!("参数下标 {target}（从 0 开始）")
        };
        println!(
            "{} {} ∈ [{}, {}]",
            b["function"].as_str().unwrap(),
            label,
            b["min"],
            b["max"]
        );
    }
    for row in v["signatureOverrides"].as_array().unwrap() {
        println!("签名修订  {}", row.as_str().unwrap());
    }
}
