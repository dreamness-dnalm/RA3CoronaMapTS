//! Offline evidence only. Never resolve a path from the manifest to an original input.
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::{Component, Path, PathBuf},
};
type Result<T> = std::result::Result<T, Value>;
const KINDS: [&str; 5] = ["build-info", "source-map", "verify", "diagnose", "compare"];
const PAIRS: [&str; 3] = ["beforeAfter", "beforeReal", "afterReal"];

fn error(status: &str, path: &str) -> Value {
    json!({"ok":false,"status":status,"path":path,"schemaVersion":1})
}
fn io_error(path: &str, e: io::Error) -> Value {
    let status = match e.kind() {
        io::ErrorKind::NotFound => "missing",
        io::ErrorKind::AlreadyExists => "exists",
        _ => "io",
    };
    let mut v = error(status, path);
    v["message"] = json!(e.to_string());
    v
}
fn relative(s: &str) -> bool {
    !s.is_empty()
        && !s.contains([':', '\\', '\0'])
        && s.split('/')
            .all(|p| !p.is_empty() && !p.ends_with(['.', ' ']))
        && Path::new(s)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}
fn safe(s: &str) -> Result<PathBuf> {
    if !relative(s) {
        return Err(error("unsafePath", s));
    }
    let mut p = PathBuf::new();
    for part in s.split('/') {
        p.push(part);
        let meta = fs::symlink_metadata(&p).map_err(|e| io_error(s, e))?;
        #[cfg(windows)]
        let link = std::os::windows::fs::MetadataExt::file_attributes(&meta) & 0x400 != 0;
        #[cfg(not(windows))]
        let link = meta.is_symlink();
        if link {
            return Err(error("unsafePath", s));
        }
    }
    Ok(p)
}
fn read(s: &str) -> Result<Vec<u8>> {
    let p = safe(s)?;
    if !p.is_file() {
        return Err(error("invalidFile", s));
    }
    fs::read(p).map_err(|e| io_error(s, e))
}
fn write(s: &str, data: &[u8]) -> Result<()> {
    fs::File::create_new(s)
        .and_then(|mut f| f.write_all(data))
        .map_err(|e| io_error(s, e))
}
fn parse(bytes: &[u8], s: &str) -> Result<Value> {
    serde_json::from_slice(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes))
        .map_err(|_| error("invalidJson", s))
}
fn business(kind: &str, v: &Value) -> Option<&'static str> {
    match kind {
        "build-info" if v["format"] == 1 && v["sourceMapSha256"].is_string() => Some("n/a"),
        "source-map"
            if v["format"] == 1 && v["locations"].is_array() && v["scripts"].is_object() =>
        {
            Some("n/a")
        }
        "verify" => v["ok"].as_bool().map(|ok| {
            if !ok
                || v["simulation"]["status"] == "failed"
                || v["stages"]["resourceConsistency"] == "mismatch"
            {
                "failed"
            } else if v["simulation"]["status"] != "passed"
                || v["stages"]["resourceConsistency"] == "unverified"
            {
                "unknown"
            } else {
                "passed"
            }
        }),
        "diagnose" if v["events"].is_array() && v["diagnostics"].is_array() => Some(
            if v["diagnostics"]
                .as_array()?
                .iter()
                .any(|d| d["severity"] == "error")
            {
                "failed"
            } else {
                "unknown"
            },
        ),
        "compare" => {
            let states = PAIRS.map(|p| &v[p]["status"]);
            if !states.iter().all(|s| {
                matches!(
                    s.as_str(),
                    Some("equal" | "different" | "incomplete" | "incomparable")
                )
            }) {
                return None;
            }
            Some(if states.iter().any(|s| *s == "different") {
                "failed"
            } else if states.iter().all(|s| *s == "equal") {
                "passed"
            } else {
                "unknown"
            })
        }
        _ => None,
    }
}
struct Item {
    source: String,
    bytes: Vec<u8>,
    value: Value,
}
type Items = BTreeMap<String, Item>;
fn manifest(items: &Items, legacy: bool) -> Result<Value> {
    let mut info_hash = Value::Null;
    let mut manifest_hash = Value::Null;
    let mut variant = Value::Null;
    let mut id = Value::Null;
    let mut map_hash = Value::Null;
    let mut entries = vec![];
    let mut mismatch = false;
    let mut unknown = false;
    for (kind, item) in items {
        let v = &item.value;
        let result = business(kind, v).ok_or_else(|| error("invalidEvidence", &item.source))?;
        let build = if !legacy && kind == "compare" {
            &Value::Null
        } else if kind == "build-info" {
            &v["debug"]["buildId"]
        } else {
            &v["buildId"]
        };
        let hash = corona::digest(&item.bytes);
        let map = match kind.as_str() {
            "source-map" => json!(hash),
            "build-info" | "diagnose" => v["sourceMapSha256"].clone(),
            "verify" if !legacy => v["build"]["sourceMapSha256"].clone(),
            _ => Value::Null,
        };
        let mut state = "matched";
        let mut identity = json!({});
        let mut known = !build.is_null();
        if !legacy {
            match kind.as_str() {
                "compare" => identity["scope"] = json!("comparison"),
                "build-info" | "source-map" | "diagnose" | "verify" => {
                    identity["scope"] = json!("single");
                    identity["sourceMapSha256"] = map.clone();
                    if kind == "build-info" {
                        identity["buildInfoSha256"] = json!(hash);
                        identity["manifestSha256"] = v["manifestSha256"].clone();
                    } else if kind == "verify" {
                        for key in ["buildInfoSha256", "manifestSha256", "variant"] {
                            identity[key] = v["build"][key].clone();
                        }
                        known = !map.is_null()
                            && !identity["buildInfoSha256"].is_null()
                            && !identity["manifestSha256"].is_null()
                            && identity["variant"] == "normal";
                    } else if kind == "diagnose" {
                        identity["buildInfoSha256"] = v["buildInfoSha256"].clone();
                        identity["logSha256"] = v["logSha256"].clone();
                        let events = v["events"].as_array().unwrap();
                        known &= !events.is_empty() && !map.is_null();
                        for event in events {
                            let observed = &event["record"]["buildId"];
                            known &= event["buildMatch"] == "matched" && observed == build;
                            if event["buildMatch"] == "mismatch"
                                || (!build.is_null()
                                    && observed.as_str().is_some_and(|s| !s.trim().is_empty())
                                    && observed != build)
                            {
                                state = "mismatch";
                            }
                        }
                    }
                    // A legacy diagnosis may omit the map's debug ID entirely.
                    if kind != "verify"
                        && !map.is_null()
                        && (kind != "diagnose"
                            || !build.is_null()
                            || !identity["buildInfoSha256"].is_null())
                    {
                        identity["variant"] =
                            json!(if build.is_null() { "normal" } else { "debug" });
                        if kind != "diagnose" {
                            known = true;
                        }
                    }
                }
                _ => unreachable!(),
            }
            for key in [
                "sourceMapSha256",
                "buildInfoSha256",
                "manifestSha256",
                "logSha256",
            ] {
                if !identity[key].is_null()
                    && !identity[key].as_str().is_some_and(|s| {
                        s.len() == 64
                            && s.bytes()
                                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                    })
                {
                    return Err(error("invalidEvidence", &item.source));
                }
            }
            if !identity["variant"].is_null()
                && identity["variant"] != "normal"
                && identity["variant"] != "debug"
            {
                return Err(error("invalidEvidence", &item.source));
            }
            if identity["variant"] == "normal" && !build.is_null() {
                state = "mismatch";
            }
        }
        for (field, expected) in [
            (build, &mut id),
            (&map, &mut map_hash),
            (&identity["buildInfoSha256"], &mut info_hash),
            (&identity["manifestSha256"], &mut manifest_hash),
            (&identity["variant"], &mut variant),
        ] {
            if field.is_null() {
                continue;
            }
            if !field.as_str().is_some_and(|s| !s.trim().is_empty()) {
                return Err(error("invalidEvidence", &item.source));
            }
            if expected.is_null() {
                *expected = field.clone()
            } else if expected != field {
                state = "mismatch"
            }
        }
        if (legacy || kind != "compare") && v["buildMatch"] == "mismatch" {
            state = "mismatch"
        }
        if state == "mismatch" {
            mismatch = true
        } else if !known || (kind == "diagnose" && v["buildMatch"] != "matched") {
            state = "unknown";
            unknown = true
        }
        entries.push(json!({"kind":kind,"source":item.source,"path":format!("{kind}.json"),"sha256":hash,"buildId":build,"buildMatch":state,"business":result}));
        if !legacy {
            entries.last_mut().unwrap()["identity"] = identity;
        }
    }
    let business = if entries.iter().any(|e| e["business"] == "failed") {
        "failed"
    } else if entries.iter().any(|e| e["business"] == "passed")
        && !entries.iter().any(|e| e["business"] == "unknown")
    {
        "passed"
    } else {
        "unknown"
    };
    let mut m = json!({"format":"ra3ts.evidence","schemaVersion":1,"buildId":id,"buildMatch":if mismatch{"mismatch"}else if unknown{"unknown"}else{"matched"},"business":business,"entries":entries});
    m["entriesSha256"] = json!(corona::digest(&serde_json::to_vec(&m["entries"]).unwrap()));
    Ok(m)
}
fn normalize(s: &str) -> String {
    #[cfg(windows)]
    let s = s.replace('\\', "/");
    s.strip_prefix("./").unwrap_or(&s).to_owned()
}
pub fn run(args: &[String]) -> Result<Value> {
    let args: Vec<_> = args
        .iter()
        .map(String::as_str)
        .filter(|a| *a != "--json")
        .collect();
    let usage = || {
        error(
            "usage",
            "evidence create DIR --<kind> FILE ... | evidence check DIR",
        )
    };
    let [op, dir, rest @ ..] = args.as_slice() else {
        return Err(usage());
    };
    let dir = normalize(dir);
    if !relative(&dir) {
        return Err(error("unsafePath", &dir));
    }
    let index = format!("{dir}/manifest.json");
    let mut items = Items::new();
    let mut expected = None;
    match *op {
        "create" if !rest.is_empty() && rest.len() % 2 == 0 => {
            if let Some((parent, _)) = dir.rsplit_once('/') {
                safe(parent)?;
            }
            for pair in rest.chunks_exact(2) {
                let kind = pair[0].strip_prefix("--").ok_or_else(usage)?;
                if !KINDS.contains(&kind) || items.contains_key(kind) {
                    return Err(usage());
                }
                let source = normalize(pair[1]);
                let bytes = read(&source)?;
                let value = parse(&bytes, &source)?;
                items.insert(
                    kind.into(),
                    Item {
                        source,
                        bytes,
                        value,
                    },
                );
            }
        }
        "check" if rest.is_empty() => {
            let m = parse(&read(&index)?, &index)?;
            if m["schemaVersion"] != 1 || m["format"] != "ra3ts.evidence" {
                return Err(error("unsupportedVersion", &index));
            }
            let invalid = || error("tampered", &index);
            for entry in m["entries"]
                .as_array()
                .filter(|a| !a.is_empty())
                .ok_or_else(invalid)?
            {
                let kind = entry["kind"].as_str().ok_or_else(invalid)?;
                let source = entry["source"]
                    .as_str()
                    .filter(|s| relative(s))
                    .ok_or_else(invalid)?;
                if !KINDS.contains(&kind)
                    || items.contains_key(kind)
                    || entry["path"] != format!("{kind}.json")
                {
                    return Err(invalid());
                }
                let file = format!("{dir}/{kind}.json");
                let bytes = read(&file)?;
                if entry["sha256"] != corona::digest(&bytes) {
                    return Err(error("tampered", &file));
                }
                let value = parse(&bytes, &file)?;
                items.insert(
                    kind.into(),
                    Item {
                        source: source.into(),
                        bytes,
                        value,
                    },
                );
            }
            expected = Some(m);
        }
        _ => return Err(usage()),
    }
    let m = manifest(&items, false)?;
    if let Some(original) = expected {
        if original != m && original != manifest(&items, true)? {
            return Err(error("tampered", &index));
        }
    } else {
        fs::create_dir(&dir).map_err(|e| io_error(&dir, e))?;
        for (kind, item) in items {
            write(&format!("{dir}/{kind}.json"), &item.bytes)?
        }
        write(&index, &serde_json::to_vec_pretty(&m).unwrap())?;
    }
    let ok = m["buildMatch"] != "mismatch";
    let report = json!({"schemaVersion":1,"ok":ok,"status":if ok{"intact"}else{"mismatch"},"manifest":index,"buildId":m["buildId"],"buildMatch":m["buildMatch"],"business":m["business"],"entries":m["entries"]});
    if ok { Ok(report) } else { Err(report) }
}
