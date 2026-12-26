use super::*;
use std::collections::BTreeSet;

pub(super) fn query(
    exe: &Path,
    files: &artifacts::Files,
    resources: bool,
) -> Result<Value, String> {
    let out = Command::new(exe)
        .args(["support", "--json"])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "support --json: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let inventory: Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    if resources && inventory["resourceProvider"]["protocolVersion"] != 1 {
        return Err("RA3VM 不支持资源协议 v1，请更新配套工具或显式移除资源参数".into());
    }
    analyze(&inventory, files)
}

pub(super) fn unavailable(reason: String, files: &artifacts::Files) -> Value {
    let empty = json!({"schemaVersion":1,"actions":[],"conditions":[],"hostFunctions":[]});
    let mut v = analyze(&empty, files).expect("valid empty inventory");
    v["status"] = json!("unavailable");
    v["reason"] = json!(reason);
    v
}

fn analyze(inv: &Value, files: &artifacts::Files) -> Result<Value, String> {
    if inv["schemaVersion"] != 1
        || ["hostFunctions", "actions", "conditions"].iter().any(|k| {
            !inv[k]
                .as_array()
                .is_some_and(|a| a.iter().all(Value::is_string))
        })
    {
        return Err("无法识别 RA3VM support v1 能力表".into());
    }
    let native: BTreeSet<_> = include_str!("../../../stdlib/native/engine.d.ts")
        .lines()
        .filter_map(|s| {
            s.strip_prefix("declare function ")?
                .split_once('(')
                .map(|p| p.0)
        })
        .collect();
    // Consume strings/comments as whole tokens so text inside them cannot become calls.
    let calls =
        regex::Regex::new(r#"--[^\n]*|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|([a-zA-Z_]\w*)\s*\("#)
            .unwrap();
    let literal = regex::Regex::new(r#"^\s*["']([A-Za-z0-9_]+)["']\s*[,)]"#).unwrap();
    let mut known = BTreeSet::new();
    let mut unknown = BTreeSet::new();
    let mut dynamic = BTreeSet::new();
    for (path, bytes) in files {
        if !path.starts_with("main") || path.extension().is_none_or(|x| x != "lua") {
            continue;
        }
        let lua = String::from_utf8_lossy(bytes);
        for cap in calls.captures_iter(&lua) {
            let Some(id) = cap.get(1) else { continue };
            let name = id.as_str();
            let category = match name {
                "ExecuteAction" => "actions",
                "EvaluateCondition" => "conditions",
                _ if native.contains(name) => "hostFunctions",
                _ => continue,
            };
            let key = if category == "hostFunctions" {
                name
            } else {
                let Some(arg) = literal.captures(&lua[cap.get(0).unwrap().end()..]) else {
                    dynamic.insert(format!(
                        "{}:{}:{name}",
                        path.display(),
                        1 + lua[..id.start()].bytes().filter(|b| *b == b'\n').count()
                    ));
                    continue;
                };
                arg.get(1).unwrap().as_str()
            };
            let label = format!("{category}:{key}");
            if inv[category].as_array().unwrap().iter().any(|v| v == key) {
                known.insert(label);
            } else {
                unknown.insert(label);
            }
        }
    }
    Ok(
        json!({"scope":"main/*.lua direct native calls","schemaVersion":1,"known":known,
        "unknown":unknown,"dynamic":dynamic,"status":if unknown.is_empty() && dynamic.is_empty() {"listed"} else {"unverified"}}),
    )
}

#[test]
fn static_calls_are_not_execution_evidence() {
    let inv =
        json!({"schemaVersion":1,"hostFunctions":["GetFrame"],"actions":["OK"],"conditions":[]});
    let mut files = artifacts::Files::new();
    files.insert(
        "main/frame.lua".into(),
        br#"GetFrame() ExecuteAction("OK",1)
EvaluateCondition("UNKNOWN") ExecuteAction(key) ExecuteAction("OK"..x)
print("EvaluateCondition(x)") -- GetNextObjectId()"#
            .to_vec(),
    );
    let v = analyze(&inv, &files).unwrap();
    assert_eq!(v["known"], json!(["actions:OK", "hostFunctions:GetFrame"]));
    assert_eq!(v["unknown"], json!(["conditions:UNKNOWN"]));
    assert_eq!(v["status"], "unverified");
    assert!(
        !unavailable("old".into(), &files)["dynamic"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(analyze(&Value::Null, &files).is_err());
}
