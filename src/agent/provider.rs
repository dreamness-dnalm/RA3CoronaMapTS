use super::*;
use corona::Program;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Read, Write};

const MAX: usize = 4 * 1024 * 1024;
pub(crate) const FIELDS: &[&str] = &[
    "instanceId",
    "maxHealth",
    "initialHealth",
    "kindOf",
    "buildCost",
    "buildTime",
    "speed",
    "portrait",
    "displayName",
    "energyProduction",
    "weaponDamage",
    "weaponRange",
    "weaponCooldownFrames",
    "armorMultiplier",
];
fn error(e: impl ToString) -> Value {
    json!({"code":"RES201","message":e.to_string(),"suggestion":"检查 SuperWB 会话、协议版本和按需快照，失效后显式重新查询"})
}
fn invalid() -> Value {
    error("无效的 MOD 资源响应或快照")
}

#[derive(Default, Clone)]
pub struct Options {
    pipe: Option<String>,
    snapshot: Option<PathBuf>,
    record: Option<PathBuf>,
}
impl Options {
    pub fn parse(a: &mut Vec<String>) -> Result<Self, Value> {
        let pipe = project_cli::option(a, "--resource-provider")?
            .map(|p| p.to_string_lossy().into_owned());
        let snapshot = project_cli::option(a, "--mod-snapshot")?;
        let record = project_cli::option(a, "--record-resources")?;
        if let Some(url) = &pipe {
            let name = url.strip_prefix("pipe://").unwrap_or("");
            if name.is_empty()
                || matches!(name, "." | "..")
                || name.len() > 200
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                || snapshot.is_some()
            {
                return Err(error("只接受本机 pipe://NAME，不能同时指定 --mod-snapshot"));
            }
        } else if record.is_some() {
            return Err(error("--record-resources 需要 --resource-provider"));
        }
        if let Some(path) = &record
            && path.try_exists().map_err(error)?
        {
            return Err(error("请指定新的快照路径，避免覆盖已有文件"));
        }
        Ok(Self {
            pipe,
            snapshot,
            record,
        })
    }
    pub fn active(&self) -> bool {
        self.pipe.is_some() || self.snapshot.is_some()
    }
    pub fn forward(&self, cmd: &mut std::process::Command) {
        if let Some(v) = &self.pipe {
            cmd.arg("--resource-provider").arg(v);
        }
        if let Some(v) = &self.snapshot {
            cmd.arg("--resources").arg(v);
        }
        if let Some(v) = &self.record {
            cmd.arg("--record-resources").arg(v);
        }
    }
    pub fn facts(&self, p: Option<&Program>, vm_records: bool) -> Result<Value, Value> {
        let ids = p
            .into_iter()
            .flat_map(|p| &p.resource_refs)
            .filter(|r| r["kind"] == "things")
            .filter_map(|r| r["value"].as_str())
            .map(str::to_owned)
            .collect::<BTreeSet<_>>();
        self.query(
            Query::Batch(ids.into_iter().collect()),
            fields(),
            !vm_records,
        )
    }
    pub fn command(&self, op: &str, a: &mut Vec<String>) -> Result<Value, Value> {
        if matches!(op, "info" | "schema") {
            if !a.is_empty() || self.record.is_some() {
                return Err(usage());
            }
            return self.query(Query::Metadata(op == "schema"), vec![], false);
        }
        let keys = project_cli::option(a, "--fields")?
            .map(|s| {
                s.to_string_lossy()
                    .split(',')
                    .map(|k| k.trim().to_owned())
                    .collect()
            })
            .unwrap_or_else(fields);
        if keys.iter().any(|k| !FIELDS.contains(&k.as_str()))
            || keys.iter().collect::<BTreeSet<_>>().len() != keys.len()
        {
            return Err(error("未知的 GameObject 字段"));
        }
        let mut number = |key, default| {
            project_cli::option(a, key)?.map_or(Ok(default), |v| {
                v.to_string_lossy().parse::<usize>().map_err(|_| usage())
            })
        };
        let page = if op == "search" {
            Some((number("--offset", 0)?, number("--limit", 20)?))
        } else {
            None
        };
        let term = match a.as_slice() {
            [s] => s,
            [k, s] if matches!(k.as_str(), "things" | "GameObject") => s,
            _ => return Err(usage()),
        };
        if term.trim().is_empty() || term.starts_with("--") {
            return Err(usage());
        }
        let q = match (op, page) {
            ("get" | "describe", _) => Query::Get(term.clone()),
            ("search", Some((offset, limit @ 1..=100))) => {
                Query::Search(term.clone(), offset, limit)
            }
            _ => return Err(usage()),
        };
        let mut v = self.query(q, keys, true)?;
        if op != "search" {
            let item = v["items"][0].clone();
            v["status"] = json!(match item["exists"].as_bool() {
                Some(true) => "found",
                Some(false) => "missing",
                None => "unknown",
            });
            v.as_object_mut()
                .unwrap()
                .extend(item.as_object().unwrap().clone());
        }
        Ok(v)
    }
    fn query(&self, q: Query, keys: Vec<String>, record: bool) -> Result<Value, Value> {
        let mut result = if let Some(url) = &self.pipe {
            let name = url[7..].to_owned();
            // CLI owns one transaction. Bound blocking Windows connect, writes and reads together.
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(live(&name, q, &keys));
            });
            rx.recv_timeout(std::time::Duration::from_secs(10))
                .map_err(|_| error("SuperWB 查询超时或连接中断"))??
        } else {
            let mut bytes = vec![];
            fs::File::open(self.snapshot.as_ref().ok_or_else(usage)?)
                .map_err(error)?
                .take(MAX as u64 + 1)
                .read_to_end(&mut bytes)
                .map_err(error)?;
            if bytes.len() > MAX {
                return Err(invalid());
            }
            let v: Value = serde_json::from_slice(&bytes).map_err(error)?;
            let mut out = metadata(&v)?;
            let mut index = BTreeMap::new();
            for item in v["items"].as_array().ok_or_else(invalid)? {
                let id = check(item)?;
                if index.insert(id, item).is_some() {
                    return Err(invalid());
                }
            }
            let ids = match q {
                Query::Metadata(schema) => {
                    out["source"] = json!("snapshot");
                    out["count"] = json!(index.len());
                    if schema {
                        out["fields"] = json!(FIELDS);
                        out["type"] = json!("GameObject");
                    }
                    return Ok(out);
                }
                Query::Get(id) => vec![id],
                Query::Batch(ids) => ids,
                Query::Search(s, o, n) => {
                    let needle = s.to_lowercase();
                    let hits: Vec<_> = index
                        .iter()
                        .filter(|(id, v)| {
                            v["exists"] == true
                                && (id.to_lowercase().contains(&needle)
                                    || contains(&v["fields"]["displayName"], &needle))
                        })
                        .map(|(id, _)| id.to_string())
                        .collect();
                    out["total"] = json!(hits.len());
                    hits.into_iter().skip(o).take(n).collect()
                }
            };
            out["items"] = json!(
                ids.iter()
                    .map(|id| project(
                        id,
                        index.get(id.as_str()).copied().unwrap_or(&Value::Null),
                        &keys
                    ))
                    .collect::<Vec<_>>()
            );
            out
        };
        if record && let Some(path) = &self.record {
            let mut snapshot = metadata(&result)?;
            snapshot["items"] = result["items"].clone();
            let bytes = serde_json::to_vec(&snapshot).map_err(error)?;
            if bytes.len() > MAX {
                return Err(error("快照超过 4 MiB"));
            }
            fs::File::create_new(path)
                .map_err(error)?
                .write_all(&bytes)
                .map_err(error)?;
        }
        result["source"] = json!(if self.pipe.is_some() {
            "SuperWB"
        } else {
            "snapshot"
        });
        Ok(result)
    }
}
fn fields() -> Vec<String> {
    FIELDS.iter().map(|s| s.to_string()).collect()
}
enum Query {
    Metadata(bool),
    Get(String),
    Batch(Vec<String>),
    Search(String, usize, usize),
}
fn string(v: &Value) -> Result<&str, Value> {
    v.as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(invalid)
}
fn metadata(v: &Value) -> Result<Value, Value> {
    if v["schemaVersion"] != 1 {
        return Err(invalid());
    }
    Ok(
        json!({"schemaVersion":1,"modFingerprint":string(&v["modFingerprint"])?,"revision":string(&v["revision"])?}),
    )
}
fn check(v: &Value) -> Result<&str, Value> {
    let id = string(&v["id"])?;
    let f = v["fields"].as_object().ok_or_else(invalid)?;
    if !matches!(v.get("exists"), Some(Value::Bool(_) | Value::Null))
        || (v["exists"] != true && !f.is_empty())
        || !v["missingFields"]
            .as_array()
            .ok_or_else(invalid)?
            .iter()
            .all(|k| {
                k.as_str()
                    .is_some_and(|s| FIELDS.contains(&s) && !f.contains_key(s))
            })
    {
        return Err(invalid());
    }
    for (k, x) in f {
        let valid = match k.as_str() {
            "kindOf" => x.as_array().is_some_and(|a| a.iter().all(Value::is_string)),
            "instanceId" => x.as_u64().is_some_and(|n| u32::try_from(n).is_ok()),
            "portrait" | "displayName" => string(x).is_ok(),
            _ => {
                FIELDS.contains(&k.as_str())
                    && x.as_f64().is_some_and(|n| {
                        (n >= 0. || k == "energyProduction")
                            && (k != "weaponCooldownFrames" || n.fract() == 0.)
                    })
            }
        };
        if !valid {
            return Err(invalid());
        }
    }
    Ok(id)
}
fn project(id: &str, v: &Value, keys: &[String]) -> Value {
    let mut f = json!({});
    let mut missing = vec![];
    for k in keys {
        if let Some(x) = v["fields"].get(k) {
            f[k] = x.clone()
        } else {
            missing.push(k)
        }
    }
    json!({"id":id,"exists":v["exists"],"fields":f,"missingFields":missing})
}
struct Rpc {
    stream: BufReader<fs::File>,
    id: u64,
}
impl Rpc {
    fn call(&mut self, method: &str, params: Value) -> Result<Value, Value> {
        self.id += 1;
        let req = json!({"jsonrpc":"2.0","id":self.id,"method":method,"params":params}).to_string();
        if req.len() >= MAX {
            return Err(invalid());
        }
        self.stream
            .get_mut()
            .write_all(format!("{req}\n").as_bytes())
            .map_err(error)?;
        let mut line = vec![];
        (&mut self.stream)
            .take(MAX as u64)
            .read_until(b'\n', &mut line)
            .map_err(error)?;
        if line.last() != Some(&b'\n') {
            return Err(error("管道断开或响应超过 4 MiB"));
        }
        let v: Value = serde_json::from_slice(&line).map_err(error)?;
        if v["jsonrpc"] != "2.0" || v["id"] != self.id {
            return Err(invalid());
        }
        if let Some(e) = v.get("error") {
            return Err(error(e));
        }
        v.get("result").cloned().ok_or_else(invalid)
    }
}
#[cfg(windows)]
fn connect(name: &str) -> Result<fs::File, Value> {
    use std::os::windows::fs::OpenOptionsExt;
    // SECURITY_SQOS_PRESENT | SECURITY_ANONYMOUS
    fs::OpenOptions::new()
        .read(true)
        .write(true)
        .security_qos_flags(0x100000)
        .open(format!(r"\\.\pipe\{name}"))
        .map_err(error)
}
#[cfg(not(windows))]
fn connect(_: &str) -> Result<fs::File, Value> {
    Err(error("实时提供方需要 Windows 本机命名管道"))
}
fn live(name: &str, q: Query, keys: &[String]) -> Result<Value, Value> {
    let mut rpc = Rpc {
        stream: BufReader::new(connect(name)?),
        id: 0,
    };
    let opened = rpc.call("resource.open", json!({"schemaVersion":1}))?;
    let mut out = metadata(&opened)?;
    let session = string(&opened["sessionId"])?;
    let base = json!({"sessionId":session,"type":"GameObject","fields":keys});
    let mut items = vec![];
    let mut seen = BTreeSet::new();
    let mut add = |v: &Value, expected: Option<&[String]>| -> Result<(), Value> {
        let id = check(v)?;
        if !seen.insert(id.to_owned()) || expected.is_some_and(|a| !a.iter().any(|s| s == id)) {
            return Err(invalid());
        }
        items.push(project(id, v, keys));
        Ok(())
    };
    match q {
        Query::Metadata(schema) => {
            let v = rpc.call(
                if schema {
                    "resource.schema"
                } else {
                    "resource.info"
                },
                json!({"sessionId":session}),
            )?;
            if schema {
                if v["schemaVersion"] != 1 || v["type"] != "GameObject" || !v["fields"].is_array() {
                    return Err(invalid());
                }
                out["type"] = v["type"].clone();
                out["fields"] = v["fields"].clone();
            } else if metadata(&v)? != out || v["sessionId"] != session {
                return Err(invalid());
            }
        }
        Query::Get(id) => {
            let mut p = base;
            p["id"] = json!(id);
            add(&rpc.call("resource.get", p)?, Some(&[id]))?;
        }
        Query::Batch(ids) => {
            for chunk in ids.chunks(64) {
                let mut p = base.clone();
                p["ids"] = json!(chunk);
                let v = rpc.call("resource.batch_get", p)?;
                let rows = v["items"].as_array().ok_or_else(invalid)?;
                if rows.len() != chunk.len() {
                    return Err(invalid());
                }
                for row in rows {
                    add(row, Some(chunk))?
                }
            }
        }
        Query::Search(s, o, n) => {
            let mut p = base;
            p["query"] = json!(s);
            p["offset"] = json!(o);
            p["limit"] = json!(n);
            let v = rpc.call("resource.search", p)?;
            let rows = v["items"].as_array().ok_or_else(invalid)?;
            if rows.len() > n || !v["total"].is_u64() {
                return Err(invalid());
            }
            out["total"] = v["total"].clone();
            for row in rows {
                add(row, None)?
            }
        }
    }
    rpc.call("resource.close", json!({"sessionId":session}))?;
    out["items"] = json!(items);
    Ok(out)
}
