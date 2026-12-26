use super::*;
use std::collections::BTreeSet;
const KINDS: [&str; 8] = [
    "players",
    "teams",
    "waypoints",
    "areas",
    "things",
    "textures",
    "strings",
    "upgrades",
];

#[derive(Default)]
pub struct Catalog {
    items: Vec<Value>,
    complete: BTreeSet<String>,
    absent_things: BTreeSet<String>,
    path: Option<PathBuf>,
}
fn matches_id(item: &Value, id: &str) -> bool {
    ["id", "symbol", "value"].iter().any(|k| item[k] == id)
}
fn kind_of(ty: &str) -> Option<&'static str> {
    match ty.trim_end_matches("[]") {
        "UpgradeEnum" => Some("upgrades"),
        "ButtonTextureEnum" => Some("textures"),
        t => corona::context::KINDS
            .iter()
            .find(|(_, x)| *x == t)
            .map(|p| p.0),
    }
}
impl Catalog {
    pub fn load(
        session: &CompilerSession,
        cfg: &Value,
        explicit: Option<PathBuf>,
        entry: Option<&str>,
    ) -> Result<Self, Value> {
        let mut c = Self::default();
        let mut paths = vec![];
        if let Some(p) = cfg["context"].as_str() {
            paths.push(Path::new(p).with_file_name("resources.json"))
        }
        if let Some(p) = cfg["base"].as_str() {
            paths.push(Path::new(p).join("resources.json"))
        }
        if let Some(dir) = entry.and_then(|s| Path::new(s).parent()) {
            paths.push(dir.join("resources.json"));
            if dir.ends_with("src") {
                if let Some(base) = dir.parent() {
                    paths.push(base.join("resources.json"))
                }
            }
        }
        paths.push("ra3ts/resources.json".into());
        c.path = explicit.or_else(|| paths.into_iter().find(|p| p.is_file()));
        if let Some(path) = &c.path {
            let data = corona::context::read(path)?;
            let invalid = || json!({"code":"RES001","file":path,"message":"资源表需符合 schemaVersion 1，检查 kind、非空 id、重复项和 completeKinds","suggestion":"重新导出 resources.json，保留未知类别的不完整状态"});
            if data["schemaVersion"] != 1 {
                return Err(invalid());
            }
            for k in data["completeKinds"].as_array().ok_or_else(invalid)? {
                let k = k.as_str().ok_or_else(invalid)?;
                if !KINDS.contains(&k) || !c.complete.insert(k.into()) {
                    return Err(invalid());
                }
            }
            let mut seen = BTreeSet::new();
            for item in data["resources"].as_array().ok_or_else(invalid)? {
                let k = item["kind"].as_str().ok_or_else(invalid)?;
                let id = item["id"].as_str().ok_or_else(invalid)?;
                if !KINDS.contains(&k)
                    || id.trim().is_empty()
                    || !seen.insert((k, id))
                    || ["source", "displayName", "portrait"]
                        .iter()
                        .any(|f| item.get(f).is_some_and(|v| !v.is_string()))
                {
                    return Err(invalid());
                }
                let mut item = item.clone();
                item["value"] = json!(id);
                c.items.push(item);
            }
        }
        for (kind, _) in corona::context::KINDS {
            if let Some(group) = session.catalog(kind) {
                if group["complete"] == true {
                    c.complete.insert(kind.into());
                }
                for mut item in group["items"].as_array().unwrap().iter().cloned() {
                    item["kind"] = json!(kind);
                    item["source"] = json!("context");
                    c.items.push(item);
                }
            }
        }
        if let Some(facts) = session
            .resource_facts()
            .and_then(|r| r["things"].as_object())
        {
            for (id, exists) in facts {
                if exists == true {
                    c.items
                        .push(json!({"kind":"things","id":id,"source":"resourceFacts"}))
                } else if exists == false {
                    if c.items
                        .iter()
                        .any(|v| v["kind"] == "things" && v["value"] == *id)
                    {
                        return Err(
                            json!({"code":"RES104","message":format!("资源目录与 resourceFacts 冲突 {id}"),"suggestion":"从同一地图及模组环境重新导出 context.json 和 resources.json"}),
                        );
                    }
                    c.absent_things.insert(id.clone());
                }
            }
        }
        Ok(c)
    }
    pub fn summary(&self) -> Value {
        json!({"file":self.path,"count":self.items.len(),"completeKinds":self.complete,"kinds":KINDS})
    }
    pub fn query(&self, op: &str, args: &[String]) -> Result<Value, Value> {
        let (kind, term) = match (op, args) {
            ("list", []) => (None, ""),
            ("list", [k]) => (Some(k.as_str()), ""),
            ("search" | "describe", [q]) => (None, q.as_str()),
            ("search" | "describe", [k, q]) => (Some(k.as_str()), q.as_str()),
            _ => return Err(usage()),
        };
        if let Some(k) = kind
            && !KINDS.contains(&k)
            && !matches!(k, "namedUnits" | "waypointGroups")
        {
            return Err(usage());
        }
        let needle = term.to_lowercase();
        let mut items: Vec<_> = self
            .items
            .iter()
            .filter(|v| {
                kind.is_none_or(|k| v["kind"] == k)
                    && if op == "describe" {
                        matches_id(v, term)
                    } else {
                        term.is_empty() || contains(v, &needle)
                    }
            })
            .cloned()
            .collect();
        // Built-ins are suggestions, never evidence for the active map.
        for s in corona::ENUMS.lines() {
            let Some((ty, key)) = s.split_once('.') else {
                continue;
            };
            let Some(k) = kind_of(ty) else { continue };
            if kind.is_some_and(|x| x != k) || self.complete.contains(k) {
                continue;
            }
            let Some(id) = corona::enum_opt::resource_value(ty, key) else {
                continue;
            };
            if k == "things" && self.absent_things.contains(&id) {
                continue;
            }
            let matches = if op == "describe" {
                term == key || term == id || term == s
            } else {
                term.is_empty()
                    || s.to_lowercase().contains(&needle)
                    || id.to_lowercase().contains(&needle)
            };
            if matches {
                items.push(
                    json!({"kind":k,"id":id,"symbol":s,"source":"stdlib","availability":"unknown"}),
                );
            }
        }
        let status = if items.iter().any(|i| i["availability"] != "unknown") {
            "found"
        } else if kind.is_some_and(|k| self.complete.contains(k))
            || op == "describe" && kind == Some("things") && self.absent_things.contains(term)
        {
            "missing"
        } else {
            "unknown"
        };
        Ok(json!({"items":items,"catalog":self.summary(),"status":status}))
    }
    pub fn diagnostics(&self, p: &corona::Program) -> Vec<Value> {
        let mut out = vec![];
        for r in &p.resource_refs {
            if p.warnings.iter().any(|w| {
                w["resourceKind"] == r["kind"]
                    && w["file"] == r["file"]
                    && w["line"] == r["line"]
                    && w["column"] == r["column"]
            }) && self.path.is_none()
            {
                continue;
            }
            let kind = r["kind"].as_str().unwrap();
            let id = r["value"].as_str();
            let actual = kind_of(r["actualType"].as_str().unwrap_or(""));
            let (code, severity, msg) = if actual.is_some_and(|k| k != kind) {
                (
                    "RES102",
                    "error",
                    format!("需要 {kind}，实际类型 {}", r["actualType"]),
                )
            } else if let Some(id) = id {
                if self.items.iter().any(|i| {
                    i["kind"] == kind
                        && i["value"].as_str().or_else(|| i["id"].as_str()) == Some(id)
                }) {
                    continue;
                }
                if self.complete.contains(kind) {
                    ("RES101", "error", format!("完整目录 {kind} 未收录 {id}"))
                } else {
                    (
                        "RES103",
                        "warning",
                        format!("{kind} 目录不完整，无法确认 {id}"),
                    )
                }
            } else {
                (
                    "RES103",
                    "warning",
                    format!("无法静态确定 {kind} 的运行时值"),
                )
            };
            out.push(diagnostic(r.clone(),code,severity,&msg,&format!("用 resource search {kind} 核对运行时值和资源类型，必要时重新导出地图目录，勿自动替换 ID")));
        }
        out
    }
}
