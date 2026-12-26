use super::*;

#[derive(Debug, Default, Clone)]
pub struct Stats {
    pub(super) used: std::collections::BTreeSet<String>,
    pub inlined: usize,
    pub folded: usize,
    pub tables: usize,
    pub bytes: usize,
}
impl Stats {
    pub fn json(&self) -> Value {
        json!({"inlined":self.inlined,"folded":self.folded,"removedTables":self.tables,"removedTableBytes":self.bytes})
    }
}

// Read only literal enum declarations from the embedded TS migrations.
pub fn resource_value(name: &str, key: &str) -> Option<String> {
    VALUES
        .get(&format!("{name}.{key}"))
        .and_then(|(_, raw)| raw.clone())
}
type Literal = (String, Option<String>);
static VALUES: LazyLock<HashMap<String, Literal>> = LazyLock::new(|| {
    let mut map = HashMap::new();
    for &(_, _, src) in MIGRATIONS {
        if !src.contains("enum ") {
            continue;
        }
        let t = syntax::tokens(src);
        for (i, w) in t.windows(3).enumerate() {
            if w[0].0 != "enum" || w[2].0 != "{" {
                continue;
            }
            let mut j = i + 3;
            while let Some([key, ("=", _), v, ("," | "}", _)]) = t.get(j..j + 4) {
                let name = format!("{}.{}", w[1].0, key.0);
                let code = if let Ok(s) = serde_json::from_str::<String>(v.0) {
                    quote(&s)
                } else if v.0.parse::<f64>().is_ok_and(f64::is_finite) {
                    v.0.into()
                } else {
                    break;
                };
                map.insert(name, (code, serde_json::from_str(v.0).ok()));
                j += 4;
            }
        }
    }
    map
});
// Mirror the Lua declaration format without compiling unreachable modules.
pub(super) fn declaration_size(name: &str) -> usize {
    let prefix = format!("{name}.");
    format!("{name} = {{\n}}\n").len()
        + VALUES
            .iter()
            .filter_map(|(k, (v, _))| {
                k.strip_prefix(&prefix)
                    .map(|key| format!("  {key} = {v},\n").len())
            })
            .sum::<usize>()
}
impl Program {
    pub(super) fn prune_local_enums(&mut self) {
        for (name, def) in &self.enum_defs {
            if !self.runtime_tables.contains(name) {
                self.init = self.init.replacen(def, "", 1);
                self.enum_stats.tables += 1;
                self.enum_stats.bytes += def.len();
            }
        }
    }
}
impl Parser<'_> {
    pub(super) fn enum_literal(&mut self, name: &str) -> Option<String> {
        let code = self
            .literals
            .get(name)
            .or_else(|| VALUES.get(name).map(|v| &v.0))?;
        if !self.literals.contains_key(name) {
            self.out
                .enum_stats
                .used
                .insert(name.split_once('.')?.0.into());
        }
        self.out.enum_stats.inlined += 1;
        Some(code.clone())
    }
    pub(super) fn keep_enum(&mut self, pos: usize, name: &str) {
        if !self.out.runtime_tables.insert(name.into()) {
            return;
        }
        let n = self.enums.get(name).map_or_else(
            || {
                let prefix = format!("{name}.");
                VALUES.keys().filter(|k| k.starts_with(&prefix)).count()
            },
            |keys| keys.len(),
        );
        if n >= 100 {
            let warning=self.at(pos,"W201",&format!("动态索引或遍历会保留 {name} 的全部 {n} 个成员。若只使用固定成员，请改用点号访问以减小地图体积。"));
            self.out.warnings.push(warning);
        }
    }
    // Only compare canonical literals. Avoid host floating point rounding and Lua truthiness.
    pub(super) fn fold_enum(&mut self, a: &Expr, op: &str, b: &Expr) -> Option<String> {
        if a.ty != b.ty
            || !(self.enums.contains_key(&a.ty) || numeric_enum(&a.ty) || string_enum(&a.ty))
        {
            return None;
        }
        let neg = match op {
            "==" | "===" => false,
            "!=" | "!==" => true,
            _ => return None,
        };
        let simple = |s: &str| {
            s.strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .is_some_and(|v| !v.contains('"'))
                || s.parse::<u16>().is_ok_and(|n| n.to_string() == s)
        };
        if !simple(&a.code) || !simple(&b.code) {
            return None;
        }
        self.out.enum_stats.folded += 1;
        Some(((a.code == b.code) ^ neg).to_string())
    }
}
