use super::*;
use std::{collections::HashSet, sync::OnceLock};

// Keep the original order even when references form cycles. Compile only reachable files.
struct Module {
    phase: &'static str,
    path: &'static str,
    ns: &'static str,
    source: &'static str,
    code: OnceLock<R<Program>>,
}
impl Module {
    fn compile(&self, source: &str) -> R<Program> {
        let p = compile_source(source, Some(self.ns)).map_err(|mut e| {
            e["file"] = json!(self.path);
            e
        })?;
        if !p.frame.is_empty() {
            return Err(json!({"code":"E402","path":self.path}));
        }
        Ok(p)
    }
    fn program(&self) -> R<&Program> {
        self.code
            .get_or_init(|| self.compile(self.source))
            .as_ref()
            .map_err(Clone::clone)
    }
}
struct Index {
    modules: Vec<Module>,
    extensions: HashMap<String, usize>,
    owners: HashMap<&'static str, Vec<usize>>,
}
static INDEX: LazyLock<R<Index>> = LazyLock::new(|| {
    let mut extensions = HashMap::new();
    let mut modules = Vec::new();
    let mut owners = HashMap::<_, Vec<usize>>::new();
    let declaration = Regex::new(r"(?m)^(?:export )?(?:namespace|class|enum) (\w+)").unwrap();
    for (i, line) in ORDER.lines().enumerate() {
        let error = || json!({"code":"E402","line":i+1,"path":line});
        let (phase, path) = line.split_once(' ').ok_or_else(error)?;
        let &(_, ns, source) = MIGRATIONS
            .get(i)
            .filter(|m| m.0 == path)
            .ok_or_else(error)?;
        for cap in declaration.captures_iter(source) {
            owners
                .entry(cap.get(1).unwrap().as_str())
                .or_default()
                .push(i);
        }
        // Unit and Team have separate extension files. Resolve calls by receiver type
        // so Unit:hunt does not pull in Team:hunt or unrelated UI methods.
        if source.trim_start().starts_with("extend ") {
            let tokens = parser(source, HashMap::new()).t;
            let mut depth = 0;
            for pair in tokens.windows(2) {
                match pair[0].0 {
                    "{" => depth += 1,
                    "}" => depth -= 1,
                    method if depth == 1 && pair[1].0 == "(" => {
                        extensions.insert(format!("{}:{method}", tokens[1].0), i);
                    }
                    _ => (),
                }
            }
        }
        // Runners are activated by the engine, so they have no ordinary call sites.
        for &owner in match ns {
            "SchedulerModuleRunner" => &["SchedulerModule"][..],
            "EventSysRunner" => &["EventSys"],
            "LuaLibAutoLoadRunner" | "lua_lib_auto_load" => &["ArchiveModule"],
            _ => &[],
        } {
            owners.entry(owner).or_default().push(i);
        }
        modules.push(Module {
            phase,
            path,
            ns,
            source,
            code: OnceLock::new(),
        });
    }
    Ok(Index {
        modules,
        owners,
        extensions,
    })
});
pub fn library() -> R<Vec<Script>> {
    INDEX
        .as_ref()
        .map_err(Clone::clone)?
        .modules
        .iter()
        .map(|m| Ok((m.phase, m.path, m.program()?.init.as_bytes())))
        .collect()
}

type Output = (&'static str, &'static str, String);
pub fn library_for(p: &Program) -> R<Vec<Output>> {
    link_with_stats(p, None)
}
pub fn link_with_stats(p: &Program, stats: Option<&mut Value>) -> R<Vec<Output>> {
    let index = INDEX.as_ref().map_err(Clone::clone)?;
    // Scan emitted Lua so erased types and contracts do not pull in runtime scripts.
    // Literal global lookups are used by a few standard modules.
    static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"getglobal\("(\w+)"\)|"(?:\\.|[^"\\])*"|[a-zA-Z_]\w*"#).unwrap()
    });
    let mut selected = HashSet::new();
    let mut todo = Vec::new();
    let scan = |lua: &str, todo: &mut Vec<usize>| {
        for cap in TOKEN.captures_iter(lua) {
            let word = cap.get(1).unwrap_or_else(|| cap.get(0).unwrap()).as_str();
            let name = ["ra3ts_new_", "ra3ts_class_", "ra3ts_tag_"]
                .iter()
                .find_map(|prefix| word.strip_prefix(prefix))
                .unwrap_or(word);
            if let Some(ids) = index.owners.get(name) {
                todo.extend(ids);
            }
        }
    };
    let dependencies = |program: &Program, todo: &mut Vec<usize>| {
        scan(&program.init, todo);
        scan(&program.frame, todo);
        for method in &program.methods {
            if let Some((owner, _)) = method.split_once(':')
                && let Some(ids) = index.owners.get(owner)
            {
                todo.extend(ids);
            }
            if let Some(&id) = index.extensions.get(method) {
                todo.push(id);
            }
        }
    };
    dependencies(p, &mut todo);
    while let Some(i) = todo.pop() {
        if !selected.insert(i) {
            continue;
        }
        let m = &index.modules[i];
        if m.ns == "lua_lib_auto_load" {
            scan("_meta", &mut todo);
        } else {
            dependencies(m.program()?, &mut todo);
        }
    }
    // Check all reachable scripts before removing declarations embedded in mixed modules.
    // Exclude the declarations themselves from the reference scan.
    let mut live = HashSet::new();
    let mut collect = |lua: &str| {
        for cap in TOKEN.captures_iter(lua) {
            let word = cap.get(1).unwrap_or_else(|| cap.get(0).unwrap()).as_str();
            if index.owners.contains_key(word) {
                live.insert(word.to_owned());
            }
        }
    };
    collect(&p.init);
    collect(&p.frame);
    for &i in &selected {
        let module = index.modules[i].program()?;
        let mut body = module.init.clone();
        for (_, def) in &module.enum_defs {
            body = body.replacen(def, "", 1);
        }
        collect(&body);
    }
    if let Some(report) = stats {
        let mut stats = p.enum_stats.clone();
        let mut candidates = std::mem::take(&mut stats.used);
        for &i in &selected {
            let module = index.modules[i].program()?;
            stats.inlined += module.enum_stats.inlined;
            stats.folded += module.enum_stats.folded;
            candidates.extend(module.enum_stats.used.iter().cloned());
            candidates.extend(module.enum_defs.iter().map(|(n, _)| n.clone()));
        }
        for name in candidates {
            if !live.contains(&name) {
                stats.tables += 1;
                stats.bytes += enum_opt::declaration_size(&name);
            }
        }
        *report = stats.json();
    }
    let included = |i: &usize| selected.contains(i);
    let mut out = Vec::new();
    for (i, m) in index.modules.iter().enumerate() {
        if !included(&i) {
            continue;
        }
        let code = if m.ns == "lua_lib_auto_load" {
            // Rebuild the generated filename array from the deployment subset.
            let files = index
                .modules
                .iter()
                .enumerate()
                .filter(|(j, script)| {
                    included(j)
                        && !matches!(script.ns, "lua_lib_auto_load" | "LuaLibAutoLoadRunner")
                })
                .map(|(_, script)| format!("{:?}", script.path.rsplit('/').next().unwrap()))
                .collect::<Vec<_>>()
                .join(", ");
            let error =
                || json!({"code":"E402","path":m.path,"message":"Invalid auto-load template"});
            let (before, rest) = m.source.split_once("const scripts = [").ok_or_else(error)?;
            let (_, after) = rest.split_once("];").ok_or_else(error)?;
            let source = format!("{before}const scripts = [{files}];{after}");
            m.compile(&source)?.init
        } else {
            let module = m.program()?;
            let mut body = module.init.clone();
            for (name, def) in &module.enum_defs {
                if !live.contains(name) {
                    body = body.replacen(def, "", 1);
                }
            }
            body
        };
        out.push((m.phase, m.path, code));
    }
    Ok(out)
}

/// Compile only the requested deployment script for offline inspection.
pub(super) fn module_lua(index: usize) -> R<&'static str> {
    Ok(&INDEX.as_ref().map_err(Clone::clone)?.modules[index]
        .program()?
        .init)
}
