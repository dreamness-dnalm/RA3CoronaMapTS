//! Immutable editor snapshot. No project data is stored in the global host tables.
use super::*;
use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
};

pub const KINDS: [(&str, &str); 7] = [
    ("things", "ThingEnum"),
    ("waypoints", "WaypointEnum"),
    ("players", "PlayerEnum"),
    ("teams", "TeamEnum"),
    ("areas", "@areas"),
    ("namedUnits", "@namedUnits"),
    ("waypointGroups", "@waypointGroups"),
];
pub fn invalid(msg: impl ToString) -> Value {
    json!({"code":"CTX001","message":msg.to_string()})
}
pub fn read(path: &Path) -> R<Value> {
    let bytes = std::fs::read(path).map_err(|e| invalid(format!("{}: {e}", path.display())))?;
    serde_json::from_slice(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(&bytes))
        .map_err(|e| invalid(format!("{}: {e}", path.display())))
}
fn field<'a>(v: &'a Value, k: &str) -> R<&'a str> {
    v[k].as_str()
        .filter(|s| !s.trim().is_empty() && !s.contains('\0'))
        .ok_or_else(|| invalid(format!("缺少有效字符串 {k}")))
}
struct Catalog {
    kind: &'static str,
    complete: bool,
    symbols: BTreeMap<String, usize>,
    values: HashSet<String>,
    policy: String,
}
pub struct ProjectContext {
    data: Value,
    catalogs: HashMap<&'static str, Catalog>,
}
impl ProjectContext {
    pub fn from_json(data: Value) -> R<Self> {
        if data["schemaVersion"] != 1 {
            return Err(invalid("上下文 schemaVersion 必须为 1"));
        }
        let snap = &data["snapshot"];
        field(snap, "mapId")?;
        if !snap["revision"].is_u64() || snap.get("dirty").is_some_and(|x| !x.is_boolean()) {
            return Err(invalid(
                "snapshot.revision 必须为非负整数，dirty 必须为布尔值",
            ));
        }
        let mut catalogs = HashMap::new();
        let mut players = HashSet::new();
        for (kind, ty) in KINDS {
            let Some(group) = data.get(kind) else {
                continue;
            };
            let complete = group["complete"]
                .as_bool()
                .ok_or_else(|| invalid(format!("{kind}.complete 必须是布尔值")))?;
            let items = group["items"]
                .as_array()
                .ok_or_else(|| invalid(format!("{kind}.items 必须是数组")))?;
            let mut ids = HashSet::new();
            let mut symbols = BTreeMap::new();
            let mut values = HashSet::new();
            for (i, item) in items.iter().enumerate() {
                let id = field(item, "id")?;
                let key = field(item, "symbol")?;
                let value = field(item, "value")?;
                let mut p = parser(key, HashMap::new());
                if !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                    || p.id().ok() != Some(key)
                    || !p.peek().is_empty()
                    || !ids.insert(id)
                    || symbols.insert(key.to_owned(), i).is_some()
                    || !values.insert(quote(value))
                {
                    return Err(invalid(format!(
                        "{kind}.items[{i}] 存在重复 id、value、symbol 或无效标识符 {key}"
                    )));
                }
                if kind == "players" {
                    players.insert(id);
                }
                if kind == "teams" && item.get("ownerId").is_some() {
                    let owner = field(item, "ownerId")?;
                    if data["players"]["complete"] == true && !players.contains(owner) {
                        return Err(invalid(format!("队伍 {key} 引用了不存在的玩家 {owner}")));
                    }
                }
            }
            catalogs.insert(
                ty,
                Catalog {
                    kind,
                    complete,
                    symbols,
                    values,
                    policy: if kind == "things" { "warning" } else { "error" }.into(),
                },
            );
        }
        if let Some(r) = data.get("resourceFacts") {
            field(r, "environmentHash")?;
            let entries = r["things"]
                .as_object()
                .ok_or_else(|| invalid("resourceFacts.things 必须是对象"))?;
            for (id, v) in entries {
                if id.trim().is_empty()
                    || id.contains(char::from(0))
                    || !(v.is_boolean() || v.is_null())
                {
                    return Err(invalid("resourceFacts.things 需要有效 ID 和布尔值或 null"));
                }
                if let Some(c) = catalogs.get("ThingEnum") {
                    let listed = c.values.contains(&quote(id));
                    if (listed || c.complete) && v.as_bool().is_some_and(|b| b != listed) {
                        return Err(invalid(format!("物体目录与资源事实冲突 {id}")));
                    }
                }
            }
        }
        facts::validate(&data)?;
        Ok(Self { data, catalogs })
    }
    pub fn validation(mut self, v: &Value) -> R<Self> {
        for (k, p) in v
            .as_object()
            .ok_or_else(|| invalid("validation 必须是对象"))?
        {
            let Some((_, ty)) = KINDS.iter().find(|(kind, _)| kind == k) else {
                return Err(invalid(format!("未知资源类别 {k}")));
            };
            let mode = p
                .as_str()
                .filter(|s| matches!(*s, "off" | "warning" | "error"))
                .ok_or_else(|| invalid("检查策略应为 off / warning / error"))?;
            if let Some(cat) = self.catalogs.get_mut(ty) {
                cat.policy = mode.into();
            }
        }
        Ok(self)
    }
    pub(super) fn resource_facts(&self) -> Option<&Value> {
        self.data.get("resourceFacts")
    }
    pub fn snapshot(&self) -> &Value {
        &self.data["snapshot"]
    }
    pub fn catalog(&self, kind: &str) -> Option<&Value> {
        KINDS
            .iter()
            .any(|(k, _)| *k == kind)
            .then(|| self.data.get(kind))
            .flatten()
    }
    pub fn member(&self, ty: &str, key: &str) -> Option<&Value> {
        let c = self.catalogs.get(ty)?;
        Some(&self.data[c.kind]["items"][*c.symbols.get(key)?])
    }
}
#[derive(Default)]
pub struct CompilerSession {
    context: Option<ProjectContext>,
}
impl CompilerSession {
    pub fn resource_facts(&self) -> Option<&Value> {
        self.context.as_ref()?.resource_facts()
    }
    pub fn catalog(&self, kind: &str) -> Option<&Value> {
        self.context.as_ref()?.catalog(kind)
    }
    pub fn provenance(&self) -> Value {
        let Some(c) = &self.context else {
            return Value::Null;
        };
        let mut environment = json!([c.data["mod"], c.data["things"]]);
        if let Some(r) = c.resource_facts() {
            environment.as_array_mut().unwrap().push(r.clone());
        }
        json!({"snapshot":c.snapshot(),"sha256":digest(&serde_json::to_vec(&c.data).unwrap()),"modSha256":digest(&serde_json::to_vec(&environment).unwrap())})
    }
    pub fn new(context: ProjectContext) -> Self {
        Self {
            context: Some(context),
        }
    }
    pub fn compile(&self, src: &str) -> R<Program> {
        compile_in(src, None, self.context.as_ref())
    }
    pub fn dependencies(&self, path: impl AsRef<Path>) -> R<Value> {
        project::dependencies(path.as_ref(), self.context.as_ref())
    }
    pub fn compile_file(&self, path: impl AsRef<Path>) -> R<Program> {
        project::compile_with(path, self.context.as_ref())
    }
}
impl Parser<'_> {
    pub(super) fn reject_context_table(&self, pos: usize, ty: &str) -> R<()> {
        if self.context.is_some_and(|c| c.catalogs.contains_key(ty)) {
            Err(self.at(
                pos,
                "CTX104",
                "上下文枚举仅支持静态成员访问，请使用 Enum.Member",
            ))
        } else {
            Ok(())
        }
    }
    pub(super) fn context_member(&self, pos: usize, name: &str) -> R<Option<Expr>> {
        let Some((ty, key)) = name.split_once('.') else {
            return Ok(None);
        };
        let Some(ctx) = self.context else {
            return Ok(None);
        };
        let Some(cat) = ctx.catalogs.get(ty) else {
            return Ok(None);
        };
        if let Some(item) = ctx.member(ty, key) {
            return Ok(Some(Expr {
                ty: ty.into(),
                code: quote(item["value"].as_str().unwrap()),
            }));
        }
        if !cat.complete && FIELDS.contains(name) {
            return Ok(None);
        }
        Err(self.resource_error(pos + 2, cat, key, true))
    }
    fn resource_error(&self, pos: usize, cat: &Catalog, key: &str, symbol: bool) -> Value {
        let ctx = self.context.unwrap();
        let mut e = self.at(
            pos,
            if symbol { "CTX101" } else { "CTX102" },
            &format!("{} 未收录 {key}，请检查地图快照或资源名称", cat.kind),
        );
        let mut choices: Vec<_> = ctx.data[cat.kind]["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v[if symbol { "symbol" } else { "value" }].as_str())
            .collect();
        choices.sort_by_cached_key(|s| {
            std::cmp::Reverse(
                s.chars()
                    .zip(key.chars())
                    .filter(|(a, b)| a.eq_ignore_ascii_case(b))
                    .count(),
            )
        });
        e["suggestions"] = json!(choices.iter().take(5).collect::<Vec<_>>());
        e["resourceKind"] = json!(cat.kind);
        e["complete"] = json!(cat.complete);
        e["snapshot"] = ctx.snapshot().clone();
        e
    }
    pub(super) fn check_resource(
        &mut self,
        pos: usize,
        e: &Expr,
        want: &str,
        name: &str,
        index: usize,
    ) -> R<()> {
        if self.out.tracing
            && e.ty != "nil"
            && HOST.as_ref().is_ok_and(|host| host.contains_key(name))
            && let Some(kind) = resources::map_kind(name, index, want, &e.ty)
        {
            // Conditional candidates are not a unique map target.
            let mut row = self.at(pos, "", "");
            row["kind"] = json!(kind);
            row["value"] = json!(self.map_value((pos, self.i)));
            self.out.map_refs.push(row);
        }
        if self.out.tracing
            && e.ty != "nil"
            && let Some(kind) = resources::reference_kind(name, index, want)
        {
            for (at, value) in self.resource_values((pos, self.i), 0) {
                let mut row = self.at(at, "", "");
                row["kind"] = json!(kind);
                row["api"] = json!(name);
                row["index"] = json!(index);
                row["actualType"] = json!(e.ty);
                row["value"] = json!(value);
                self.out.resource_refs.push(row);
            }
        }
        let Some(ctx) = self.context else {
            return Ok(());
        };
        let Some(ty) = resources::resource_type(name, index, want) else {
            return Ok(());
        };
        let cat = ctx.catalogs.get(ty);
        let facts = ctx.resource_facts().filter(|_| ty == "ThingEnum");
        if (facts.is_none() && cat.is_none_or(|c| c.policy == "off")) || e.ty == "nil" {
            return Ok(());
        }
        if e.ty != ty && KINDS.iter().any(|(_, t)| *t == e.ty) {
            return Err(self.at(pos, "CTX105", &format!("此处需要 {ty}")));
        }
        for (at, key) in self.resource_values((pos, self.i), 0) {
            let mut diag = if let Some(id) = key {
                if let Some(r) = facts {
                    match r["things"][&id].as_bool() {
                        Some(true) => continue,
                        Some(false) => {
                            let mut d =
                                self.at(at, "CTX102", &format!("当前资源环境不存在物体 {id}"));
                            d["resourceKind"] = json!("things");
                            d["value"] = json!(id);
                            d["environmentHash"] = r["environmentHash"].clone();
                            d["snapshot"] = ctx.snapshot().clone();
                            return Err(d);
                        }
                        None => self.at(at, "CTX103", &format!("物体 {id} 的资源事实未知")),
                    }
                } else {
                    let c = cat.unwrap();
                    if c.values.contains(&quote(&id)) {
                        continue;
                    }
                    let d = self.resource_error(at, c, &id, false);
                    if c.complete && c.policy == "error" {
                        return Err(d);
                    }
                    d
                }
            } else {
                self.at(
                    at,
                    "CTX103",
                    &format!("无法静态确认 {ty} 的值，请核对运行时来源"),
                )
            };
            diag["resourceKind"] = json!(KINDS.iter().find(|(_, kind)| *kind == ty).unwrap().0);
            diag["severity"] = json!("warning");
            self.out.warnings.push(diag);
        }
        Ok(())
    }
}
