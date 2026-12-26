use super::*;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
struct Graph {
    sources: BTreeMap<String, String>,
    stack: Vec<PathBuf>,
    exports: HashMap<PathBuf, HashMap<String, String>>,
    edits: BTreeMap<usize, (usize, usize, String)>,
    files: Vec<(PathBuf, usize, usize)>,
    source: String,
}

/// Resolve local static imports in source order, with one initialization per file.
/// Qualify dependency bindings before emitting a single ordered Lua program.
pub fn compile_file(entry: impl AsRef<Path>) -> R<Program> {
    compile_with(entry, None)
}
pub(super) fn compile_with(
    entry: impl AsRef<Path>,
    ctx: Option<&context::ProjectContext>,
) -> R<Program> {
    let mut g = Graph::default();
    g.visit(entry.as_ref())?;
    compile_in(&g.source, None, ctx)
        .map(|mut program| {
            program.sources = g.sources.clone();
            for row in program
                .locations
                .iter_mut()
                .chain(&mut program.effects)
                .chain(&mut program.resource_refs)
                .chain(&mut program.map_refs)
                .chain(&mut program.user_calls)
                .chain(&mut program.runtime_checks)
            {
                g.locate(row);
                row.as_object_mut().unwrap().retain(|k, _| {
                    matches!(
                        k.as_str(),
                        "file"
                            | "line"
                            | "column"
                            | "lua"
                            | "luaLine"
                            | "effects"
                            | "api"
                            | "execution"
                            | "loop"
                            | "depth"
                            | "kind"
                            | "value"
                            | "index"
                            | "actualType"
                            | "caller"
                            | "event"
                            | "enable"
                            | "handler"
                            | "call"
                            | "requiresCount"
                    )
                });
            }
            for w in &mut program.warnings {
                g.locate(w);
            }
            for (&offset, f) in &mut program.functions {
                if let Some((path, _, line)) =
                    g.files.iter().rev().find(|(_, start, _)| *start <= offset)
                {
                    f["file"] = json!(path);
                    f["line"] = json!(f["line"].as_u64().unwrap() - *line as u64);
                    if let Some((_, _, original)) = g.edits.get(&offset) {
                        f["name"] = json!(original);
                    }
                }
            }
            for c in &mut program.checks {
                if let Some(obj) = c.as_object_mut() {
                    obj.remove("contractOffset");
                }
            }
            program
        })
        .map_err(|mut e| {
            g.locate(&mut e);
            e
        })
}
pub(super) fn dependencies(path: &Path, ctx: Option<&context::ProjectContext>) -> R<Value> {
    let mut graph = Graph::default();
    graph.visit(path)?;
    let mut p = parser(&graph.source, HashMap::new());
    p.context = ctx;
    let mut report = p.dependencies()?;
    for key in ["references", "unresolved"] {
        for r in report[key].as_array_mut().unwrap() {
            graph.locate(r)
        }
    }
    Ok(report)
}
impl Graph {
    fn locate(&self, e: &mut Value) {
        let g = self;
        let offset = e["start"].as_u64().unwrap_or_default() as usize;
        if let Some((path, start, line)) =
            g.files.iter().rev().find(|(_, start, _)| *start <= offset)
        {
            e["file"] = json!(path);
            let mut delta = 0isize;
            let mut columns = 0isize;
            let line_start = g.source[..offset].rfind('\n').map_or(0, |v| v + 1);
            for (&at, (old, new, _)) in g.edits.range(*start..offset) {
                delta += *new as isize - *old as isize;
                if at >= line_start {
                    columns += *new as isize - *old as isize;
                }
            }
            if let Some(col) = e["column"].as_u64() {
                e["column"] = json!((col as usize).saturating_add_signed(-columns));
            }
            if let Some((old, new, name)) = g.edits.get(&offset) {
                e["found"] = json!(name);
                if let Some(end) = e["end"].as_u64() {
                    e["end"] = json!(end as usize - new + old);
                }
            }
            for key in ["start", "end"] {
                if let Some(n) = e[key].as_u64() {
                    e[key] = json!(
                        (n as usize)
                            .saturating_sub(*start)
                            .saturating_add_signed(-delta)
                    )
                }
            }
            if let Some(n) = e["line"].as_u64() {
                e["line"] = json!((n as usize).saturating_sub(*line))
            }
        }
    }
}

impl Graph {
    fn visit(&mut self, input: &Path) -> R<PathBuf> {
        let io = |e: std::io::Error| json!({"code":"E001","file":input,"message":e.to_string()});
        let path = fs::canonicalize(input).map_err(io)?;
        if self.exports.contains_key(&path) {
            return Ok(path);
        }
        if self.stack.contains(&path) || self.stack.len() >= 64 {
            return Err(
                json!({"code":"E250","file":path,"chain":self.stack,"message":"导入形成循环或深度超过 64 层，请检查依赖链"}),
            );
        }
        self.stack.push(path.clone());
        let source = fs::read_to_string(&path).map_err(io)?;
        self.sources.insert(
            path.strip_prefix(self.stack[0].parent().unwrap())
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/"),
            digest(source.as_bytes()),
        );
        let src = source.strip_prefix('\u{feff}').unwrap_or(&source);
        let mut p = parser(src, HashMap::new());
        let mut output = src.as_bytes().to_vec();
        let mut exported = HashMap::new();
        let mut bindings = HashMap::new();
        let mut local_names = vec![];
        let mut member_positions = std::collections::HashSet::new();
        let mut owner = None;
        let mut first_token = 0;
        let mut imports = std::collections::HashSet::new();
        let mut imports_open = true;
        let mut depth = 0;
        let result = (|| -> R<()> {
            while !p.peek().is_empty() {
                let pos = p.i;
                if depth == 0 && p.eat("import") {
                    if !imports_open {
                        return Err(p.at(pos, "E251", "请将 import 放到文件开头"));
                    }
                    let mut names = vec![];
                    if p.eat("{") {
                        loop {
                            let n = p.id()?;
                            let alias = if p.eat("as") { p.id()? } else { n };
                            names.push((n, alias));
                            if p.eat("}") {
                                break;
                            }
                            p.need(",")?;
                        }
                        p.need("from")?;
                    }
                    let spec: String = serde_json::from_str(p.peek())
                        .map_err(|_| p.err("E251", "需要双引号相对路径"))?;
                    if !spec.starts_with("./") && !spec.starts_with("../") {
                        return Err(p.err("E251", "仅支持本地相对路径"));
                    }
                    p.i += 1;
                    p.need(";")?;
                    let mut dep = path.parent().unwrap().join(spec);
                    if dep.extension().is_none() {
                        dep.set_extension("ts");
                    }
                    if dep.extension().and_then(|x| x.to_str()) != Some("ts") {
                        return Err(p.at(pos, "E251", "只能导入 .ts 文件"));
                    }
                    let resolved = self.visit(&dep)?;
                    for (n, alias) in names {
                        if let Some(binding) = self.exports[&resolved].get(n) {
                            imports.insert(alias);
                            if bindings.insert(alias, binding.clone()).is_some() {
                                return Err(p.at(pos, "E254", "导入别名冲突"));
                            }
                        } else {
                            return Err(p.at(pos, "E252", &format!("依赖没有导出 {n}")));
                        }
                    }
                    for b in &mut output[p.t[pos].1..p.t[p.i - 1].1 + 1] {
                        if *b != b'\n' && *b != b'\r' {
                            *b = b' '
                        }
                    }
                    first_token = p.i;
                    continue;
                }
                imports_open = false;
                if depth == 1
                    && let Some(kind) = owner
                {
                    let prev = p.t[pos - 1].0;
                    let next = p.t[pos + 1].0;
                    if (matches!(kind, "class" | "interface")
                        && matches!(
                            prev,
                            "{" | "}" | ";" | "private" | "public" | "static" | "readonly"
                        )
                        && matches!(next, "(" | ":" | "?"))
                        || (kind == "enum" && matches!(prev, "{" | ",") && next == "=")
                        || (kind == "namespace" && matches!(prev, "function" | "const" | "let"))
                    {
                        member_positions.insert(pos);
                    }
                }
                if depth == 0 && matches!(p.peek(), "class" | "interface" | "enum") {
                    owner = Some(p.peek());
                }
                if depth == 0 && p.eat("export") {
                    let kind = p.peek();
                    owner = Some(kind);
                    if !matches!(
                        kind,
                        "const"
                            | "let"
                            | "function"
                            | "class"
                            | "type"
                            | "interface"
                            | "enum"
                            | "namespace"
                    ) {
                        return Err(p.err("E253", "不支持此导出声明"));
                    }
                    p.i += 1;
                    let n = p.id()?;
                    local_names.push((n, true, pos));
                    if kind == "namespace" {
                        depth += 1;
                        p.need("{")?;
                    }
                    if kind != "namespace" {
                        output[p.t[pos].1..p.t[pos].1 + 6].fill(b' ')
                    }
                    continue;
                }
                if depth == 0 && matches!(p.peek(), "let" | "const") && p.t[pos + 1].0 == "[" {
                    let mut j = pos + 2;
                    while let Some((key, _)) = p.t.get(j) {
                        if matches!(*key, "" | "]") {
                            break;
                        }
                        if *key != "," {
                            local_names.push((*key, false, j));
                        }
                        j += 1;
                    }
                }
                if depth == 0
                    && matches!(
                        p.peek(),
                        "let"
                            | "const"
                            | "function"
                            | "class"
                            | "type"
                            | "interface"
                            | "enum"
                            | "prove"
                    )
                    && p.t.get(pos + 1).is_some_and(|t| {
                        t.0.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                    })
                    && (pos == 0 || !matches!(p.t[pos - 1].0, "declare" | "(" | "." | "?."))
                {
                    local_names.push((p.t[pos + 1].0, false, pos));
                }
                match p.peek() {
                    "{" => depth += 1,
                    "}" => {
                        depth -= 1;
                        if depth == 0 {
                            owner = None;
                        }
                    }
                    _ => {}
                }
                p.i += 1;
            }
            Ok(())
        })();
        result.map_err(|mut e| {
            if e.get("file").is_none() {
                e["file"] = json!(path)
            }
            e
        })?;
        let module = self.files.len();
        let entry = self.stack.len() == 1;
        for (n, public, pos) in local_names {
            let binding = if entry {
                n.to_owned()
            } else {
                format!("ra3ts_module{module}_{n}")
            };
            if bindings.insert(n, binding.clone()).is_some() {
                let mut err = p.at(pos, "E254", "本地声明与导入或已有声明冲突");
                err["file"] = json!(path);
                return Err(err);
            }
            if public {
                exported.insert(n.into(), binding);
            }
        }
        // Rename only lexical identifiers. Table keys and member selectors keep their public spelling.
        let mut linked = String::new();
        let mut last = 0;
        for i in first_token..p.t.len() - 1 {
            let (token, at) = p.t[i];
            if token.starts_with("ra3ts_module") {
                let mut e = p.at(i, "E254", "ra3ts_module 前缀保留给模块链接器");
                e["file"] = json!(path);
                return Err(e);
            }
            let Some(binding) = bindings.get(token) else {
                continue;
            };
            let prev = if i > 0 { p.t[i - 1].0 } else { "" };
            if member_positions.contains(&i)
                || binding == token
                || matches!(prev, "." | "?.")
                || (matches!(
                    prev,
                    "{" | "," | ";" | "readonly" | "private" | "public" | "static"
                ) && p.t[i + 1].0 == ":")
            {
                continue;
            }
            if imports.contains(token)
                && (i == first_token || matches!(prev, ";" | "{" | "}"))
                && matches!(
                    p.t[i + 1].0,
                    "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "++" | "--"
                )
            {
                let mut e = p.at(i, "E254", "导入绑定只读，请调用导出函数修改状态");
                e["file"] = json!(path);
                return Err(e);
            }
            linked.push_str(std::str::from_utf8(&output[last..at]).unwrap());
            self.edits.insert(
                self.source.len() + linked.len(),
                (token.len(), binding.len(), token.into()),
            );
            linked.push_str(binding);
            last = at + token.len();
        }
        linked.push_str(std::str::from_utf8(&output[last..]).unwrap());
        self.files.push((
            path.clone(),
            self.source.len(),
            self.source.matches('\n').count(),
        ));
        self.source.push_str(&linked);
        self.source.push('\n');
        self.exports.insert(path.clone(), exported);
        self.stack.pop();
        Ok(path)
    }
}
