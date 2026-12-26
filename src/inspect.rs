//! Offline queries over the same sources and signatures used by the compiler.
use super::*;
use std::{fs, path::Path};
const DATA: (&str, &[&str]) = include!(concat!(env!("OUT_DIR"), "/catalog.rs"));
pub static METADATA: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(DATA.0.trim_start_matches('\u{feff}')).expect("metadata/api.json")
});
pub static RECIPES: LazyLock<Vec<Value>> = LazyLock::new(|| {
    DATA.1
        .iter()
        .map(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).expect("recipes/*.json"))
        .collect()
});
const PORTS: &[&str] = include!(concat!(env!("OUT_DIR"), "/ports.rs"));
const SAFETY: &str = include_str!("../stdlib/safety.txt");
const CONTRACTS: &str = include_str!("../stdlib/contracts.txt");
struct Def {
    file: usize,
    code: &'static str,
    doc: String,
}
fn doc(before: &str) -> String {
    let Some(text) = before.trim_end().strip_suffix("*/") else {
        return String::new();
    };
    text.rsplit_once("/**")
        .filter(|(_, d)| !d.contains("*/"))
        .map(|(_, d)| {
            d.lines()
                .map(|l| l.trim().trim_start_matches('*').trim())
                .collect::<Vec<_>>()
                .join("\n")
                .trim()
                .to_owned()
        })
        .unwrap_or_default()
}
static DEFS: LazyLock<HashMap<String, Def>> = LazyLock::new(|| {
    let mut defs = HashMap::new();
    for (file, &(_, ns, src)) in MIGRATIONS.iter().enumerate() {
        let t = syntax::tokens(src);
        let mut depth = 0;
        let mut owner = "";
        let mut class = false;
        let mut starts = vec![];
        for (i, &(word, at)) in t.iter().enumerate() {
            let next = t.get(i + 1).map_or("", |p| p.0);
            if depth == 0 && matches!(word, "namespace" | "class" | "extend" | "enum") {
                owner = next;
                class = matches!(word, "class" | "extend");
                let start = src[..at].rfind('\n').map_or(0, |n| n + 1);
                if word != "extend" {
                    starts.push((owner.to_string(), start, 0));
                }
            }
            if depth == 1 && next == "(" && (class || t[i - 1].0 == "function") {
                let start = src[..at].rfind('\n').map_or(0, |n| n + 1);
                let key = if word == "constructor" {
                    format!("{owner}.new")
                } else if class {
                    format!("{owner}:{word}")
                } else {
                    format!("{owner}.{word}")
                };
                starts.push((key, start, 1));
            }
            match word {
                "{" => depth += 1,
                "}" => {
                    depth -= 1;
                    if starts.last().is_some_and(|(_, _, d)| *d == depth) {
                        let (key, start, _) = starts.pop().unwrap();
                        defs.insert(
                            key,
                            Def {
                                file,
                                code: src[start..at + 1].trim(),
                                doc: doc(&src[..start]),
                            },
                        );
                    }
                }
                _ => (),
            }
        }
        defs.entry(ns.into()).or_insert(Def {
            file,
            code: src,
            doc: String::new(),
        });
    }
    defs
});
fn missing(name: &str) -> Value {
    json!({"code":"E403","name":name,"message":"没有对应的标准库实现，请用 ra3ts api 查询名称。类方法用 Unit:is_alive，引擎函数只有声明。"})
}
fn native(name: &str) -> Option<&'static str> {
    static N: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| {
        NATIVE
            .lines()
            .filter_map(|l| Some((l.strip_prefix("declare function ")?.split_once('(')?.0, l)))
            .collect()
    });
    N.get(name).copied()
}
pub fn source(name: &str, lua: bool) -> R<String> {
    let Some(def) = DEFS.get(name) else {
        if !lua && let Some(s) = native(name) {
            return Ok(s.into());
        }
        return Err(missing(name));
    };
    let member = name.contains(['.', ':']);
    if !lua {
        return Ok(if member {
            def.code
        } else {
            MIGRATIONS[def.file].2
        }
        .to_owned());
    }
    let data = linker::module_lua(def.file)?;
    if !member {
        return Ok(data.to_owned());
    }
    let symbol = if let Some(cls) = name.strip_suffix(".new") {
        format!("ra3ts_new_{cls}")
    } else if name.contains(':') {
        format!("ra3ts_class_{name}")
    } else {
        name.into()
    };
    let marker = format!("function {symbol}(");
    let start = data
        .match_indices(&marker)
        .find(|(i, _)| *i == 0 || data[..*i].ends_with('\n'))
        .ok_or_else(|| missing(name))?
        .0;
    // Generated Lua uses quoted strings and explicit end-delimited blocks.
    static BLOCK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#""(?:\\.|[^"\\])*"|\b(?:function|if|do|end)\b"#).unwrap());
    let mut depth = 0;
    for m in BLOCK.find_iter(&data[start..]) {
        match m.as_str() {
            "end" => depth -= 1,
            "function" | "if" | "do" => depth += 1,
            _ => continue,
        }
        if depth == 0 {
            return Ok(data[start..start + m.end()].into());
        }
    }
    Err(missing(name))
}
fn entries(filter: &str, exact: bool) -> Vec<Value> {
    let mut out = vec![];
    for (kind, rows) in [("function", API), ("enum", ENUMS), ("field", MEMBERS)] {
        let query = filter.to_lowercase();
        for row in rows.lines().filter(|s| {
            s.contains(filter)
                || !exact
                    && (s.to_lowercase().contains(&query)
                        || METADATA
                            .get(s.split_whitespace().next().unwrap_or(""))
                            .is_some_and(|v| v.to_string().to_lowercase().contains(&query)))
        }) {
            let mut words = row.split_whitespace();
            let Some(name) = words.next() else { continue };
            let owner = name.split(['.', ':']).next().unwrap();
            if exact && name != filter && owner != filter {
                continue;
            }
            let mut v = json!({"kind":kind,"name":name});
            if kind == "function" {
                if let Some(meta) = METADATA[name].as_object() {
                    v.as_object_mut().unwrap().extend(meta.clone());
                }
                v["effects"] = effects(name);
                v["returns"] = json!(words.next());
                let params = words.collect::<Vec<_>>();
                v["resourceParameters"] = json!(resources::metadata(name, &params));
                v["parameters"] = json!(params);
            } else if kind == "field" {
                v["type"] = json!(words.next());
            }
            if let Some(d) = DEFS.get(name).or_else(|| DEFS.get(owner)) {
                v["file"] = json!(PORTS[d.file]);
                if let Some(m) = DEFS.get(name) {
                    v["declaration"] = json!(m.code.split('{').next().unwrap().trim());
                    if !m.doc.is_empty() {
                        v["documentation"] = json!(m.doc);
                    }
                }
            } else if let Some(s) = native(name) {
                v["declaration"] = json!(s);
            }
            out.push(v);
        }
    }
    out
}
pub fn api(filter: &str) -> Value {
    json!({"version":env!("CARGO_PKG_VERSION"),"items":entries(filter,false)})
}
// Reviewed direct effects only. Unknown is never a purity guarantee.
pub(super) fn effects(name: &str) -> Value {
    static INDEX: std::sync::LazyLock<std::collections::HashMap<&str, Vec<&str>>> =
        std::sync::LazyLock::new(|| {
            include_str!("../stdlib/effects.txt")
                .lines()
                .map(|line| {
                    let mut fields = line.split_whitespace();
                    (fields.next().unwrap(), fields.collect())
                })
                .collect()
        });
    let mut tags = INDEX.get(name).cloned().unwrap_or_default();
    for tag in METADATA[name]["effects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        if !tags.contains(&tag) {
            tags.push(tag)
        }
    }
    if tags.is_empty() {
        tags.push("unknown")
    }
    json!(tags)
}
pub fn describe(name: &str) -> R<Value> {
    let items = entries(name, true);
    let resources: Vec<_> = items
        .iter()
        .flat_map(|i| i["resourceParameters"].as_array().into_iter().flatten())
        .collect();
    let mut result = json!({"name":name,"items":items,"resourceParameters":resources});
    if let Some(meta) = METADATA[name].as_object() {
        result.as_object_mut().unwrap().extend(meta.clone());
        result["effects"] = effects(name);
    }
    if let Some(d) = DEFS.get(name) {
        result["file"] = json!(PORTS[d.file]);
        result["luaPath"] = json!(MIGRATIONS[d.file].0);
        if !d.doc.is_empty() {
            result["documentation"] = json!(d.doc);
        }
    } else if items.is_empty() {
        return Err(missing(name));
    }
    let matches = |s: &&str| {
        s.split_whitespace()
            .next()
            .is_some_and(|n| n == name || n.split(['.', ':']).next() == Some(name))
    };
    result["signatureOverrides"] = json!(CONTRACTS.lines().filter(matches).collect::<Vec<_>>());
    result["bounds"]=json!(SAFETY.lines().filter(matches).map(|s|{
 let a:Vec<_>=s.split_whitespace().collect();
 json!({"function":a[0],"target":a[1],"min":a[2].parse::<i64>().ok(),"max":a[3].parse::<i64>().ok()})
 }).collect::<Vec<_>>());
    Ok(result)
}
pub fn export(dir: &Path) -> R<Value> {
    let io = |e: std::io::Error| json!({"code":"E404","path":dir,"message":e.to_string()});
    if let Some(parent) = dir.parent() {
        fs::create_dir_all(parent).map_err(io)?;
    }
    fs::create_dir(dir).map_err(io)?;
    let write = |name: &str, data: &str| -> R<()> {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).map_err(io)?;
        fs::write(path, data).map_err(io)
    };
    for (i, (_, _, src)) in MIGRATIONS.iter().enumerate() {
        write(PORTS[i].strip_prefix("stdlib/").unwrap(), src)?;
    }
    for (name, data) in [
        ("api.txt", API),
        ("enums.txt", ENUMS),
        ("fields.txt", MEMBERS),
        ("contracts.txt", CONTRACTS),
        ("effects.txt", include_str!("../stdlib/effects.txt")),
        ("resources.txt", include_str!("../stdlib/resources.txt")),
        ("safety.txt", SAFETY),
        ("order.txt", ORDER),
        ("native/engine.d.ts", NATIVE),
        ("LICENSE", include_str!("../stdlib/LICENSE")),
        ("VERSION", include_str!("../stdlib/VERSION")),
    ] {
        write(name, data)?;
    }
    Ok(json!({"path":dir,"scripts":MIGRATIONS.len(),"version":env!("CARGO_PKG_VERSION")}))
}

#[test]
fn inspect_api_sources() {
    for row in API.lines() {
        let name = row.split_whitespace().next().unwrap();
        let ts = source(name, false).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(!ts.is_empty());
        if native(name).is_some() {
            continue;
        }
        let lua = source(name, true).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(Vm::new().parse(&lua), "{name}: {lua}");
    }
}
