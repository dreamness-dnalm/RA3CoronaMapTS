use super::*;
use std::collections::BTreeMap;
use std::io::{self, Read};

fn location(line: &str) -> Option<(&'static str, u64)> {
    for name in ["init.lua", "frame.lua"] {
        for (offset, _) in line.match_indices(name) {
            if line[..offset]
                .ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '.' | '-'))
            {
                continue;
            }
            let tail = &line[offset + name.len()..];
            let Some(rest) = tail
                .strip_prefix(':')
                .or_else(|| tail.strip_prefix("': line "))
                .or_else(|| tail.strip_prefix("\": line "))
            else {
                continue;
            };
            let rest = rest
                .trim_start()
                .strip_prefix("line ")
                .unwrap_or(rest.trim_start());
            let digits = rest.split(|c: char| !c.is_ascii_digit()).next()?;
            if let Ok(n) = digits.parse() {
                return Some((name, n));
            }
        }
    }
    None
}
pub fn read(a: &[String], usage: &Value) -> Result<Value, Value> {
    let lookup = a[0] == "locate";
    if a.len() != if lookup { 4 } else { 3 } {
        return Err(usage.clone());
    }
    let dir = Path::new(&a[1]);
    let err = |e: io::Error| json!({"code":"E001","message":e.to_string()});
    let stale =
        || json!({"code":"E349","message":"源映射或 Lua 与构建记录不符，请使用对应的构建目录"});
    let bytes = fs::read(dir.join("source-map.json")).map_err(err)?;
    let info: Value = serde_json::from_slice(&fs::read(dir.join("build-info.json")).map_err(err)?)
        .map_err(|_| stale())?;
    let map: Value = serde_json::from_slice(&bytes).map_err(|_| stale())?;
    if map["format"] != 1 || info["sourceMapSha256"] != corona::digest(&bytes) {
        return Err(stale());
    }
    for name in ["init.lua", "frame.lua"] {
        if let Some(hash) = map["scripts"].get(name) {
            if hash != &corona::digest(&fs::read(dir.join("main").join(name)).map_err(|_| stale())?)
            {
                return Err(stale());
            }
        }
    }
    let mut index = BTreeMap::new();
    for row in map["locations"].as_array().ok_or_else(stale)? {
        index.insert(
            (
                row["lua"].as_str().ok_or_else(stale)?,
                row["luaLine"].as_u64().ok_or_else(stale)?,
            ),
            row,
        );
    }
    if lookup {
        let n = a[3]
            .parse::<u64>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or_else(|| usage.clone())?;
        return index
            .get(&(a[2].strip_prefix("main/").unwrap_or(&a[2]), n))
            .map(|v| (*v).clone())
            .ok_or_else(|| json!({"code":"E350","message":"该行没有对应的源语句"}));
    }
    let mut input = String::new();
    if a[2] == "-" {
        io::stdin().read_to_string(&mut input).map_err(err)?;
    } else {
        input = fs::read_to_string(&a[2]).map_err(err)?;
    }
    let mut mapped = 0;
    let entries: Vec<_> = input
        .lines()
        .enumerate()
        .map(|(i, line)| {
            let source = location(line).and_then(|key| index.get(&key));
            mapped += usize::from(source.is_some());
            json!({"logLine":i+1,"raw":line,"source":source})
        })
        .collect();
    Ok(
        json!({"mapped":mapped,"unmapped":entries.len()-mapped,"entries":entries,"sourceMapSha256":info["sourceMapSha256"]}),
    )
}
