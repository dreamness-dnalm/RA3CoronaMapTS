pub mod baseline;
pub mod context;
mod facts;
mod resources;
pub fn digest(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}
mod generics;
mod project;
mod records;
mod solver;
mod syntax;
mod temporal;
mod verify;
pub use project::compile_file;
mod arrays;
mod callbacks;
mod classes;
mod loops;
mod vm;
use regex::Regex;
use serde_json::{Value, json};
use std::{collections::HashMap, sync::LazyLock};
use vm::Vm;
pub mod enum_opt;
mod mapping;
pub const ENUMS: &str = include_str!("../stdlib/enums.txt");
static FIELDS: LazyLock<std::collections::HashSet<&str>> =
    LazyLock::new(|| ENUMS.lines().collect());
fn numeric_enum(name: &str) -> bool {
    matches!(name, "StanceEnum" | "LoggerLevelEnum" | "LoggerTargetEnum")
}
fn string_enum(name: &str) -> bool {
    static NAMES: LazyLock<std::collections::HashSet<&str>> = LazyLock::new(|| {
        ENUMS
            .lines()
            .filter_map(|row| row.split_once('.').map(|x| x.0))
            .collect()
    });
    name.ends_with("Enum") && name != "ColorEnum" && !numeric_enum(name) && NAMES.contains(name)
}
pub const API: &str = include_str!("../stdlib/api.txt");
pub const MEMBERS: &str = include_str!("../stdlib/fields.txt");
static ATTRS: LazyLock<HashMap<&str, &str>> =
    LazyLock::new(|| MEMBERS.lines().filter_map(|l| l.split_once(' ')).collect());
pub const ORDER: &str = include_str!("../stdlib/order.txt");
// A fixed parameter drops extra Lua results without converting false to nil.
const CHOICE: &str = "function ra3ts_box(v) if v ~= nil then return {v} end end\nfunction ra3ts_take(t) return t[1] end\n";
const FIRST: &str = "function ra3ts_first(value) return value end\n";
const BOOL: &str =
    "function ra3ts_bool(value) if value then return true else return false end end\n";
type R<T> = Result<T, Value>;
#[derive(Default, Debug)]
pub struct Program {
    pub locations: Vec<Value>,
    pub effects: Vec<Value>,
    pub resource_refs: Vec<Value>,
    pub user_calls: Vec<Value>,
    pub map_refs: Vec<Value>,
    pub runtime_checks: Vec<Value>,
    tracing: bool,
    pub enum_stats: enum_opt::Stats,
    enum_defs: Vec<(String, String)>,
    runtime_tables: std::collections::BTreeSet<String>,
    pub facts: Vec<Value>,
    pub sources: std::collections::BTreeMap<String, String>,
    pub warnings: Vec<Value>,
    pub init: String,
    pub frame: String,
    pub cases: usize,
    pub functions: std::collections::BTreeMap<usize, Value>,
    pub checks: Vec<Value>,
    pub methods: std::collections::HashSet<String>,
}
#[derive(Clone)]
struct Sig {
    args: Vec<String>,
    ret: String,
    pure: bool,
    user: bool,
}
#[derive(Clone)]
struct Expr {
    code: String,
    ty: String,
}
struct Parser<'a> {
    context: Option<&'a context::ProjectContext>,
    generic: generics::Generics,
    guards: HashMap<usize, String>,
    proven_reads: std::collections::HashSet<usize>,
    in_arrow: bool,
    expected: HashMap<usize, Sig>,
    arrow_signatures: HashMap<usize, Sig>,
    private: HashMap<String, String>,
    literals: HashMap<String, String>,
    enums: HashMap<String, std::collections::HashSet<String>>,
    records: records::Records,
    classes: classes::Classes,
    src: &'a str,
    t: Vec<(&'a str, usize)>,
    i: usize,
    constants: std::collections::HashSet<String>,
    vars: HashMap<String, Expr>,
    funcs: HashMap<String, Sig>,
    returns: Option<String>,
    returned: bool,
    switches: Vec<(usize, usize)>,
    loops: Vec<usize>,
    locals: usize,
    pure: bool,
    depth: usize,
    block_depth: usize,
    caller: String,
    defs: String,
    out: Program,
}
static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)\s+|//[^\n]*|/\*.*?\*/|[a-zA-Z_][a-zA-Z_0-9]*|[0-9]+(?:\.[0-9]+)?|"(?:[^"\\\r\n]|\\.)*"|\?\.|\?\?|\+\+|--|[+*/%\-]=|===|!==|==|!=|<=|>=|&&|\|\||."#).unwrap()
});
pub const NATIVE: &str = include_str!("../stdlib/native/engine.d.ts");
fn parser(src: &str, funcs: HashMap<String, Sig>) -> Parser<'_> {
    let mut t = syntax::tokens(src);
    t.push(("", src.len()));
    Parser {
        generic: Default::default(),
        guards: Default::default(),
        proven_reads: Default::default(),
        in_arrow: false,
        expected: Default::default(),
        arrow_signatures: Default::default(),
        private: Default::default(),
        literals: Default::default(),
        enums: Default::default(),
        records: Default::default(),
        classes: Default::default(),
        context: None,
        src,
        t,
        i: 0,
        constants: Default::default(),
        vars: HashMap::new(),
        funcs,
        pure: false,
        returns: None,
        returned: false,
        switches: vec![],
        loops: vec![],
        locals: 0,
        depth: 0,
        block_depth: 0,
        caller: String::new(),
        defs: String::new(),
        out: Program::default(),
    }
}
static HOST: LazyLock<R<HashMap<String, Sig>>> = LazyLock::new(|| {
    let mut p = parser(NATIVE, HashMap::new());
    while !p.peek().is_empty() {
        p.need("declare")?;
        p.declare()?;
    }
    let mut funcs = p.funcs;
    for row in API
        .lines()
        .filter(|s| s.split_whitespace().next().unwrap().contains(['.', ':']))
        .chain([
            "type string any",
            "print unknown ...",
            "assert unknown boolean",
            "tostring string any",
        ])
    {
        let mut f = row.split_whitespace();
        let name = f.next().unwrap();
        funcs.insert(
            name.into(),
            Sig {
                ret: f.next().unwrap().into(),
                args: f.map(String::from).collect(),
                pure: false,
                user: false,
            },
        );
    }
    Ok(funcs)
});
pub fn compile(src: &str) -> R<Program> {
    compile_source(src, None)
}
fn compile_source(src: &str, replace: Option<&str>) -> R<Program> {
    compile_in(src, replace, None)
}
fn compile_in(
    src: &str,
    replace: Option<&str>,
    context: Option<&context::ProjectContext>,
) -> R<Program> {
    let mut funcs = HOST.as_ref().map_err(Clone::clone)?.clone();
    if let Some(ns) = replace {
        let prefix = format!("{ns}.");
        funcs.retain(|n, _| !n.starts_with(&prefix));
    }
    let mut p = parser(src, funcs);
    p.out.tracing = replace.is_none();
    p.context = context;
    let folded = facts::collect(&p)?;
    if !folded.is_empty() {
        let mut tokens = Vec::with_capacity(p.t.len());
        let mut cursor = 0;
        for (start, end, value) in &folded {
            tokens.extend_from_slice(&p.t[cursor..*start]);
            let at = p.t[*start].1;
            tokens.push((value.as_str(), at));
            let expr = p.t[*start..*end].iter().map(|t| t.0).collect::<String>();
            p.out.facts.push(
                json!({"expression":expr,"value":serde_json::from_str::<Value>(value).unwrap()}),
            );
            cursor = *end;
        }
        tokens.extend_from_slice(&p.t[cursor..]);
        p.t = tokens;
    }
    if replace.is_none()
        && p.t.iter().any(|t| {
            matches!(
                t.0,
                "int" | "invariant" | "decreases" | "ensures" | "requires" | "prove" | "implements"
            )
        })
    {
        verify::prepare(&mut p)?;
    }
    let mut functions = String::new();
    while !p.peek().is_empty() {
        let start = p.i;
        let before = p.out.init.len();
        if replace.is_none()
            && p.peek() == "model"
            && p.t
                .get(p.i + 2)
                .is_some_and(|t| matches!(t.0, "{" | "implements"))
        {
            p.i += 1;
            p.model(false)?;
        } else if replace.is_some() && p.eat("extend") {
            let name = p.id()?;
            if !matches!(name, "Unit" | "Team") {
                return Err(p.err("E225", "不支持该库类的扩展"));
            }
            p.need("{")?;
            while !p.eat("}") {
                let key = p.peek();
                p.funcs.remove(&format!("{name}:{key}"));
                p.vars.insert(
                    "this".into(),
                    Expr {
                        code: "self".into(),
                        ty: name.into(),
                    },
                );
                p.constants.insert("self".into());
                p.procedure(None, Some(name))?;
                p.vars.remove("this");
            }
        } else if replace.is_some() && p.peek() == "export" && p.t[p.i + 1].0 == "class" {
            p.i += 2;
            let name = p.peek();
            let tag = match name {
                "Filter" => "filter_tag",
                "FilterBuilder" => "filter_builder_tag",
                "Unit" => "unit_tag",
                "Player" => "player_tag",
                "Team" => "team_tag",
                "RichArray" => "rich_array_tag",
                "StateMachine" => "state_machine_tag",
                _ => return Err(p.err("E225", "库类型没有对应的 tag")),
            };
            p.funcs
                .retain(|key, _| !key.starts_with(&format!("{name}:")));
            p.class(Some(tag))?;
        } else if p.peek() == "type" && p.t.get(p.i + 1).is_some_and(|t| t.0 != "(") {
            p.i += 1;
            p.record_decl(true)?
        } else if p.eat("interface") {
            p.record_decl(false)?
        } else if p.eat("enum") {
            p.enumeration(replace.is_some())?
        } else if p.eat("class") {
            p.class(None)?
        } else if p.eat("export") {
            p.need("namespace")?;
            let ns = p.id()?;
            if matches!(
                ns,
                "ra3ts_init_state" | "ra3ts_init_site" | "ra3ts_init_reported"
            ) {
                return Err(p.err("E204", "该命名空间名保留给初始化诊断"));
            }
            if p.funcs.keys().any(|key| key.starts_with(&format!("{ns}.")))
                || p.vars.contains_key(ns)
            {
                return Err(p.err("E204", "命名空间已存在"));
            }
            p.out.init.push_str(&format!("{ns} = {{}}\n"));
            p.need("{")?;
            while !p.eat("}") {
                if replace.is_some() && p.eat("function") {
                    let id = p.peek();
                    p.private
                        .insert(id.into(), format!("ra3ts_internal_{ns}_{id}"));
                    p.procedure(None, None)?;
                    continue;
                }
                p.need("export")?;
                if p.eat("let") {
                    let key = p.id()?;
                    let qualified = format!("{ns}.{key}");
                    if p.vars.contains_key(&qualified) || p.funcs.contains_key(&qualified) {
                        return Err(p.err("E204", "命名空间成员重复"));
                    }
                    p.need(":")?;
                    let ty = p.ty()?;
                    p.need("=")?;
                    let i = p.i;
                    let value = p.expr(1)?;
                    p.check(i, &value, &ty)?;
                    p.need(";")?;
                    p.out
                        .init
                        .push_str(&format!("{qualified} = {}\n", value.code));
                    p.vars.insert(
                        qualified.clone(),
                        Expr {
                            code: qualified,
                            ty,
                        },
                    );
                } else {
                    p.need("function")?;
                    p.procedure(Some(ns), None)?;
                }
            }
        } else if p.eat("declare") {
            p.declare()?
        } else if p.eat("function") {
            let start = p.i;
            let vars = p.vars.clone();
            if !p.guards.is_empty()
                && p.t[start..]
                    .iter()
                    .find(|t| t.0 == "{")
                    .is_some_and(|t| p.guards.contains_key(&t.1))
            {
                p.procedure(None, None)?;
            } else if let Err(e) = p.function(false) {
                if !matches!(e["code"].as_str(), Some("E101" | "E301" | "E201" | "E102")) {
                    return Err(e);
                }
                p.i = start;
                p.vars = vars;
                p.depth = 0;
                p.pure = false;
                p.procedure(None, None)?;
            }
        } else if p.eat("prove") {
            p.function(true)?
        } else if p.eat("frame") {
            let first = p.out.effects.len();
            let users = p.out.user_calls.len();
            let s = p.block()?;
            for call in p.out.effects[first..]
                .iter_mut()
                .chain(&mut p.out.user_calls[users..])
            {
                if call["execution"] != "callback" {
                    call["execution"] = json!("frame");
                }
            }
            p.out.frame.push_str(&s);
        } else {
            let s = p.statement()?;
            p.out.init.push_str(&s);
        }
        if p.out.tracing && p.out.init.len() > before {
            let chunk = p.out.init.split_off(before);
            let chunk = mapping::mark(start, &chunk);
            if p.t[start].0 == "function" {
                functions.push_str(&chunk);
            } else {
                p.out.init.push(mapping::TOP_LEVEL);
                p.out.init.push_str(&chunk);
            }
        }
    }
    if replace.is_none() {
        p.out.prune_local_enums();
        p.out.layout_init(functions);
    }
    let user_init = !p.out.init.is_empty();
    if p.out.init.contains("ra3ts_first(") || p.out.frame.contains("ra3ts_first(") {
        p.out.init.insert_str(0, FIRST);
    }
    if p.out.init.contains("ra3ts_bool(") || p.out.frame.contains("ra3ts_bool(") {
        p.out.init.insert_str(0, BOOL);
    }
    if p.out.init.contains("ra3ts_take(") || p.out.frame.contains("ra3ts_take(") {
        p.out.init.insert_str(0, CHOICE);
    }
    for (needle, helper) in [
        (
            "ra3ts_hold(",
            "function ra3ts_hold(v) ra3ts_receiver = v return v ~= nil end\nfunction ra3ts_get() local v = ra3ts_receiver ra3ts_receiver = nil return v end\n",
        ),
        (
            "ra3ts_set(",
            "function ra3ts_set(a, i, v) if i < 0 or i > getn(a) or floor(i) ~= i or v == nil then error(\"E246: invalid dense array write\") end if i == getn(a) then tinsert(a, v) else a[i+1] = v end end\n",
        ),
    ] {
        if p.out.init.contains(needle) || p.out.frame.contains(needle) {
            p.out.init.insert_str(0, helper);
        }
    }
    if p.out.tracing {
        p.extract_locations(user_init)?;
    }
    for s in [&p.out.init, &p.out.frame] {
        if !s.is_empty() && !Vm::new().parse(s) {
            return Err(p.err("E401", "Lua 4 拒绝了生成代码，请缩短表达式或拆分脚本"));
        }
    }
    Ok(p.out)
}
fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for b in s.bytes() {
        match b {
            32..=126 if b != 34 && b != 92 => out.push(b as char),
            _ => out.push_str(&format!("\\{b:03}")),
        }
    }
    out.push('"');
    out
}
impl<'a> Parser<'a> {
    fn peek(&self) -> &'a str {
        self.t[self.i].0
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.peek() == s && !s.is_empty() {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn err(&self, c: &str, msg: &str) -> Value {
        self.at(self.i, c, msg)
    }
    fn at(&self, i: usize, c: &str, msg: &str) -> Value {
        let (tok, pos) = self.t[i];
        let before = &self.src[..pos];
        json!({"code":c,"line":before.matches('\n').count()+1,"column":before.rsplit('\n').next().unwrap().encode_utf16().count()+1,"start":pos,"end":pos+tok.len(),"found":tok,"message":msg})
    }
    fn need(&mut self, s: &str) -> R<()> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(self.err("E101", &format!("请在此处使用 {s}")))
        }
    }
    fn id(&mut self) -> R<&'a str> {
        let s = self.peek();
        if !s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            || matches!(
                s,
                "true"
                    | "false"
                    | "if"
                    | "else"
                    | "function"
                    | "const"
                    | "let"
                    | "return"
                    | "prove"
                    | "frame"
                    | "nil"
                    | "null"
            )
        {
            return Err(self.err("E102", "请使用非保留的 ASCII 标识符"));
        }
        self.i += 1;
        Ok(s)
    }
    fn enumeration(&mut self, library: bool) -> R<()> {
        let origin = self.i - 1;
        let pos = self.i;
        let name = self.id()?;
        if self.enums.contains_key(name)
            || self.vars.contains_key(name)
            || (!library && FIELDS.iter().any(|k| k.starts_with(&format!("{name}."))))
        {
            return Err(self.at(pos, "E204", "枚举名重复"));
        }
        self.need("{")?;
        let mut keys = std::collections::HashSet::new();
        let mut code = format!("{name} = {{\n");
        while !self.eat("}") {
            let key = self.id()?;
            if !keys.insert(key.to_owned()) {
                return Err(self.err("E204", "枚举成员重复"));
            }
            self.need("=")?;
            let i = self.i;
            let value = self.expr(1)?;
            if self.i != i + 1
                || !matches!(value.ty.as_str(), "string" | "number")
                || !self.t[i]
                    .0
                    .starts_with(|c: char| c == '"' || c.is_ascii_digit())
            {
                return Err(self.at(i, "E223", "枚举成员需要显式字符串或数字常量"));
            }
            self.literals
                .insert(format!("{name}.{key}"), value.code.clone());
            code.push_str(&format!("  {key} = {},\n", value.code));
            if self.eat("}") {
                break;
            }
            self.need(",")?;
        }
        self.enums.insert(name.into(), keys);
        code.push_str("}\n");
        if self.out.tracing {
            code = mapping::mark(origin, &code);
        }
        self.out.init.push_str(&code);
        self.out.enum_defs.push((name.into(), code));
        Ok(())
    }
    fn declare(&mut self) -> R<()> {
        self.need("function")?;
        let pos = self.i;
        let name = self.id()?;
        if self.vars.contains_key(name) || self.funcs.contains_key(name) {
            return Err(self.at(pos, "E204", "声明已存在"));
        }
        self.need("(")?;
        let mut args = Vec::new();
        if !self.eat(")") {
            loop {
                if self.eat(".") {
                    self.need(".")?;
                    self.need(".")?;
                    self.id()?;
                    self.need(":")?;
                    let (_, signature) = self.rest_type()?;
                    args.push(signature);
                    break;
                }
                self.id()?;
                let optional = self.eat("?");
                self.need(":")?;
                let mut ty = self.ty()?;
                if optional {
                    ty.push('?');
                }
                args.push(ty);
                if self.eat(")") {
                    break;
                }
                self.need(",")?;
            }
        }
        self.need(":")?;
        let ret = if self.eat("void") {
            "unknown".into()
        } else {
            self.result_type()?
        };
        self.need(";")?;
        self.funcs.insert(
            name.into(),
            Sig {
                args,
                ret,
                pure: false,
                user: false,
            },
        );
        Ok(())
    }
    fn ty(&mut self) -> R<String> {
        let mut types = Vec::new();
        loop {
            let pos = self.i;
            let mut name = if self.eat("(") {
                self.function_type()?
            } else if self.eat("nil") {
                "nil".to_string()
            } else if self.eat("function") {
                "function".into()
            } else {
                self.id()?.to_owned()
            };
            if let Some(var) = self.generic.scope.get(&name) {
                name = var.clone();
            } else if self.generic.types.contains_key(&name) {
                name = self.specialize_type(&name)?;
            } else if name == "Matrix" {
                name = "number[][]".into();
            } else if name == "Record" && self.eat("<") {
                let key = self.id()?;
                if !matches!(key, "string" | "number") {
                    return Err(self.at(pos, "E243", "Record 键必须是 string 或 number"));
                }
                self.need(",")?;
                let value = self.ty()?;
                if value.contains('|') || value.starts_with("Record<") || value == "nil" {
                    return Err(self.at(
                        pos,
                        "E243",
                        "Record 值需要单一非空类型，读取时自动包含 nil",
                    ));
                }
                if self.peek() == ">=" {
                    let pos = self.t[self.i].1;
                    self.t[self.i] = ("=", pos + 1);
                } else {
                    self.need(">")?;
                }
                name = format!("Record<{key}:{value}>");
            } else if !matches!(
                name.as_str(),
                "nil" | "number" | "string" | "boolean" | "function" | "table" | "any" | "unknown"
            ) && !name.starts_with("#fn")
                && self.record_type(&name).is_none()
                && name != "MapEvent"
                && !self.enums.contains_key(&name)
                && !self.known_class(&name)
                && !API
                    .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .any(|s| s == name)
            {
                return Err(self.at(pos, "E202", "未知类型，请使用基本类型或已登记的库类型"));
            }
            if let Some(alias) = self.record_type(&name) {
                name = alias;
            }
            while self.eat("[") {
                self.need("]")?;
                name.push_str("[]");
            }
            types.push(name);
            if !self.eat("|") {
                break;
            }
        }
        Ok(types.join("|"))
    }
    fn check(&self, i: usize, e: &Expr, want: &str) -> R<()> {
        let compatible = |actual: &str, expected: &str| {
            actual == expected
                || (expected == "function" && actual.starts_with("#fn"))
                || matches!(expected, "any" | "unknown")
                || (actual == "never[]" && expected.ends_with("[]"))
                || (expected == "table"
                    && (actual.ends_with("[]") || actual.starts_with("Record<")))
                || (expected == "string" && string_enum(actual))
                || (actual == "string" && string_enum(expected))
                || (actual == "string[]" && expected.strip_suffix("[]").is_some_and(string_enum))
                || (expected == "number" && numeric_enum(actual))
                || self.implements(actual, expected)
                || self.record_matches(actual, expected)
        };
        if e.ty
            .split('|')
            .all(|a| want.split('|').any(|b| compatible(a, b)))
        {
            Ok(())
        } else {
            Err(self.at(
                i,
                "E203",
                &format!(
                    "需要 {}，实际为 {}，请检查参数或表达式类型",
                    self.describe(want),
                    self.describe(&e.ty)
                ),
            ))
        }
    }
    fn enter(&mut self) -> R<()> {
        self.depth += 1;
        if self.depth > 48 {
            Err(self.err("E109", "嵌套过深，请拆分表达式"))
        } else {
            Ok(())
        }
    }
    fn expr(&mut self, min: u8) -> R<Expr> {
        self.enter()?;
        let start = self.i;
        let s = self.peek();
        let mut lhs = if matches!(self.t.get(start + 1..start + 3), Some([("=", _), (">", _)]))
            && s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        {
            self.arrow(start)?
        } else if self.eat("`") {
            self.template()?
        } else if self.eat("{") {
            self.literal()?
        } else if self.eat("[") {
            self.array()?
        } else if self.eat("(") {
            if self.starts_arrow() {
                self.arrow(start)?
            } else {
                let e = self.expr(1)?;
                self.need(")")?;
                e
            }
        } else if self.eat("!") || self.eat("-") {
            let e = self.expr(7)?;
            let (op, ty) = if s == "!" {
                ("not", "boolean")
            } else {
                ("-", "number")
            };
            if s == "-" {
                self.check(start, &e, ty)?;
            }
            Expr {
                code: format!("({op} {})", e.code),
                ty: ty.into(),
            }
        } else if self.eat("true") || self.eat("false") || self.eat("nil") {
            Expr {
                code: s.into(),
                ty: if s == "nil" { "nil" } else { "boolean" }.into(),
            }
        } else if s.starts_with('"') {
            let v = serde_json::from_str::<String>(s)
                .map_err(|_| self.err("E103", "请使用 JSON 字符串转义"))?;
            self.i += 1;
            Expr {
                code: quote(&v),
                ty: "string".into(),
            }
        } else if s.starts_with(|c: char| c.is_ascii_digit()) {
            if !s.parse::<f64>().is_ok_and(f64::is_finite) {
                return Err(self.err("E104", "数值超出范围"));
            }
            self.i += 1;
            Expr {
                code: s.into(),
                ty: "number".into(),
            }
        } else {
            self.reference(false)?
        };
        loop {
            let op = self.peek();
            let prec = match op {
                "||" | "??" => 1,
                "&&" => 2,
                "==" | "===" | "!=" | "!==" => 3,
                "<" | ">" | "<=" | ">=" => 4,
                "+" | "-" => 5,
                "*" | "/" | "%" => 6,
                _ => break,
            };
            if prec < min {
                break;
            }
            let pos = self.i;
            self.i += 1;
            let guard = if op == "&&" {
                self.narrow(start, pos)
            } else {
                HashMap::new()
            };
            let rhs = self.expr(prec + 1)?;
            self.vars.extend(guard);

            if op == "??" {
                let mut types: Vec<_> = lhs.ty.split('|').filter(|t| *t != "nil").collect();
                for t in rhs.ty.split('|') {
                    if t == "never[]" && types.iter().any(|t| t.ends_with("[]")) {
                        continue;
                    }
                    if !types.contains(&t) {
                        types.push(t)
                    }
                }
                lhs = Expr {
                    ty: types.join("|"),
                    code: format!("ra3ts_take(ra3ts_box({}) or {{{}}})", lhs.code, rhs.code),
                };
                continue;
            }
            let ty = match prec {
                1 | 2 => "boolean",
                3 => &lhs.ty,
                5 if op == "+" && self.check(pos, &lhs, "string").is_ok() => "string",
                _ => "number",
            };
            if prec >= 4 {
                self.check(pos, &lhs, ty)?;
                self.check(pos, &rhs, ty)?;
            }
            if matches!(op, "/" | "%") && rhs.code.parse::<f64>() == Ok(0.0) {
                return Err(self.at(pos, "E315", "除数不能为零"));
            }
            let lua = match op {
                "&&" => "and",
                "||" => "or",
                "===" => "==",
                "!=" | "!==" => "~=",
                "+" if ty == "string" => "..",
                _ => op,
            };
            let folded = self.fold_enum(&lhs, op, &rhs);
            lhs = Expr {
                code: if let Some(v) = folded {
                    v
                } else if op == "%" {
                    format!("mod({}, {})", lhs.code, rhs.code)
                } else if prec <= 2 {
                    format!("ra3ts_bool({} {lua} {})", lhs.code, rhs.code)
                } else {
                    format!("({} {lua} {})", lhs.code, rhs.code)
                },
                ty: if prec <= 4 {
                    "boolean".into()
                } else {
                    ty.into()
                },
            };
        }
        if min == 1 && self.eat("?") {
            let end = self.i - 1;
            let guard = self.narrow(start, end);
            let yes = self.expr(1)?;
            self.vars.extend(guard);
            self.need(":")?;
            let inverse = self.inverse_guard(start, end);
            let no = self.expr(1)?;
            self.vars.extend(inverse);
            let mut types: Vec<_> = yes.ty.split('|').collect();
            for t in no.ty.split('|') {
                if !types.contains(&t) {
                    types.push(t)
                }
            }
            lhs = Expr {
                ty: types.join("|"),
                code: format!(
                    "ra3ts_take(({} and {{{}}}) or {{{}}})",
                    lhs.code, yes.code, no.code
                ),
            };
        }
        self.depth -= 1;
        Ok(lhs)
    }
    fn name(&mut self) -> R<String> {
        let mut n = self.id()?.to_owned();
        while self.eat(".") {
            n.push('.');
            n.push_str(self.id()?)
        }
        Ok(n)
    }
    // Complement only a single test. Inverting a conjunction one term at a time is unsound.
    fn inverse_guard(&mut self, start: usize, end: usize) -> HashMap<String, Expr> {
        let terms = self.t[start..end].iter().map(|t| t.0).collect::<Vec<_>>();
        let (key, op, kind) = match terms.as_slice() {
            [key, op, "nil"] => (*key, *op, "nil"),
            ["type", "(", key, ")", op, kind] => (*key, *op, kind.trim_matches('"')),
            _ => return HashMap::new(),
        };
        if !matches!(op, "===" | "==" | "!==" | "!=")
            || !matches!(
                kind,
                "number" | "boolean" | "string" | "nil" | "function" | "table"
            )
        {
            return HashMap::new();
        }
        let mut saved = HashMap::new();
        if let Some(v) = self.vars.get_mut(key) {
            let positive = op.starts_with('!');
            let mut parts =
                v.ty.split('|')
                    .filter(|t| (*t == kind || kind == "table" && t.ends_with("[]")) == positive)
                    .collect::<Vec<_>>();
            if positive && matches!(v.ty.as_str(), "any" | "unknown") {
                parts = vec![kind];
            }
            if !parts.is_empty() {
                saved.insert(key.into(), v.clone());
                v.ty = parts.join("|");
            }
        }
        saved
    }
    fn narrow(&mut self, start: usize, end: usize) -> HashMap<String, Expr> {
        let mut saved = HashMap::new();
        let seq = &self.t[start..end];
        if seq.iter().any(|t| matches!(t.0, "||" | "?" | "??")) {
            return saved;
        }
        let mut level = 0;
        let mut begin = 0;
        for index in 0..=seq.len() {
            if let Some((token, _)) = seq.get(index) {
                match *token {
                    "(" | "[" | "{" => level += 1,
                    ")" | "]" | "}" => level -= 1,
                    _ => {}
                }
                if level != 0 || *token != "&&" {
                    continue;
                }
            }
            let terms: Vec<_> = seq[begin..index].iter().map(|t| t.0).collect();
            begin = index + 1;
            let (key, test) = match terms.as_slice() {
                [key, "!=" | "!==", "nil"] => (*key, "non_nil"),

                ["type", "(", key, ")", "!=" | "!==", kind]
                    if matches!(
                        *kind,
                        "\"string\"" | "\"number\"" | "\"boolean\"" | "\"table\"" | "\"function\""
                    ) =>
                {
                    let key = *key;
                    if let Some(v) = self.vars.get_mut(key) {
                        let kind = kind.trim_matches('"');
                        let parts =
                            v.ty.split('|')
                                .filter(|t| *t != kind && !(kind == "table" && t.ends_with("[]")))
                                .collect::<Vec<_>>();
                        if !parts.is_empty() {
                            saved.entry(key.into()).or_insert_with(|| v.clone());
                            v.ty = parts.join("|");
                        }
                    }
                    continue;
                }
                ["type", "(", key, ")", "==" | "===", kind] => (*key, *kind),
                _ => continue,
            };
            let Some(v) = self.vars.get_mut(key) else {
                continue;
            };
            if matches!(v.ty.as_str(), "any" | "unknown")
                && matches!(
                    test,
                    "\"string\"" | "\"number\"" | "\"table\"" | "\"boolean\"" | "\"function\""
                )
            {
                saved.entry(key.to_owned()).or_insert_with(|| v.clone());
                v.ty = test.trim_matches('"').into();
                continue;
            }
            let matched: Vec<_> =
                v.ty.split('|')
                    .filter(|t| match test {
                        "non_nil" => *t != "nil",

                        "\"table\"" => t.ends_with("[]") || *t == "table",
                        "\"string\"" => *t == "string" || (t.ends_with("Enum") && !numeric_enum(t)),
                        "\"boolean\"" => *t == "boolean",
                        "\"number\"" => *t == "number" || numeric_enum(t),
                        _ => false,
                    })
                    .collect();
            if !matched.is_empty() {
                saved.entry(key.to_owned()).or_insert_with(|| v.clone());
                v.ty = matched.join("|");
            }
        }
        saved
    }
    fn reference(&mut self, statement: bool) -> R<Expr> {
        let start = self.i;
        let mut called = false;
        let mut e = if self.eat("new") {
            let c = self.id()?;
            if !self.known_class(c) {
                return Err(self.at(
                    start,
                    "E220",
                    "只能 new 已声明的地图类，库类型请使用工厂函数",
                ));
            }
            let class = if self.generic.types.contains_key(c) {
                self.specialize_type(c)?
            } else {
                c.into()
            };
            called = true;
            self.call(
                start,
                &format!("{class}:constructor"),
                &format!("ra3ts_new_{c}"),
            )?
        } else if let Some(v) = self.vars.get(self.peek()).cloned() {
            self.i += 1;
            v
        } else {
            let name = self.name()?;
            self.access(start, &name)?;
            if let Some(v) = self.vars.get(&name).cloned() {
                v
            } else if self.peek() == "("
                || (self.peek() == "<" && self.generic.functions.contains_key(&name))
            {
                called = true;
                self.call(start, &name, &name)?
            } else if !self.pure
                && self.peek() == "["
                && (self.enums.contains_key(&name)
                    || FIELDS.iter().any(|k| k.starts_with(&format!("{name}."))))
            {
                self.reject_context_table(start, &name)?;
                self.need("[")?;
                let pos = self.i;
                let key = self.expr(1)?;
                self.check(pos, &key, "string")?;
                self.need("]")?;
                let literal = if self.i == pos + 2 && self.t[pos].0.starts_with('"') {
                    let k: String = serde_json::from_str(self.t[pos].0).unwrap();
                    self.enum_literal(&format!("{name}.{k}"))
                } else {
                    None
                };
                if literal.is_none() {
                    self.keep_enum(start, &name);
                }
                let value = match name.as_str() {
                    "ColorEnum" => "Color",
                    "EventSys_EventType" => "string",
                    _ => &name,
                };
                Expr {
                    ty: format!("{value}|nil"),
                    code: literal.unwrap_or_else(|| format!("{name}[{}]", key.code)),
                }
            } else if !self.pure
                && let Some(value) = self.context_member(start, &name)?
            {
                value
            } else if !self.pure
                && (FIELDS.contains(name.as_str())
                    || name.split_once('.').is_some_and(|(n, k)| {
                        self.enums.get(n).is_some_and(|keys| keys.contains(k))
                    }))
            {
                Expr {
                    ty: if name.starts_with("EventSys_EventType.") {
                        "string".into()
                    } else if name.starts_with("ColorEnum.") {
                        "Color".into()
                    } else {
                        name.split_once('.').unwrap().0.into()
                    },
                    code: self.enum_literal(&name).unwrap_or(name),
                }
            } else if !self.pure && self.funcs.get(&name).is_some_and(|s| s.user) {
                Expr {
                    ty: self.signature(self.funcs[&name].clone()),
                    code: self
                        .private
                        .get(&name)
                        .cloned()
                        .unwrap_or_else(|| format!("cts_{name}")),
                }
            } else {
                return Err(self.at(start, "E201", "找不到变量，请先声明；纯函数只能引用参数"));
            }
        };
        if !called && self.peek() == "(" && e.ty.starts_with("#fn") {
            e = self.call(start, &e.ty, &e.code)?;
            called = true;
        }
        if statement && !called && self.peek() == "(" && e.ty == "function" && !self.pure {
            self.need("(")?;
            let mut args = Vec::new();
            if !self.eat(")") {
                loop {
                    args.push(self.expr(1)?.code);
                    if self.eat(")") {
                        break;
                    }
                    self.need(",")?;
                }
            }
            e.code = format!("{}({})", e.code, args.join(", "));
            e.ty = "unknown".into();
            called = true;
        }
        let mut guards = Vec::new();
        while matches!(self.peek(), "." | "[" | "?.") {
            let optional = self.eat("?.");
            if optional {
                if self.pure {
                    return Err(self.err("E301", "可选链不能用于证明"));
                }
                guards.push(format!("ra3ts_hold({})", e.code));
                e.code = "ra3ts_get()".into();
                e.ty =
                    e.ty.split('|')
                        .filter(|t| *t != "nil")
                        .collect::<Vec<_>>()
                        .join("|");
                if self.peek() == "(" && e.ty.starts_with("#fn") {
                    e = self.call(start, &e.ty, &e.code)?;
                    called = true;
                    continue;
                }
            }
            if self.eat("[") {
                e = self.index(e)?;
                called = false;
                continue;
            }
            if !optional {
                self.need(".")?;
            }
            let pos = self.i;
            let member = self.id()?;
            if e.ty.split('|').any(|t| t == "nil") {
                return Err(self.at(pos, "E212", "对象可能为空，请先用 if (obj !== nil) 判空"));
            }
            if let Some(element) = e.ty.strip_suffix("[]")
                && member == "push"
            {
                self.need("(")?;
                let i = self.i;
                let value = self.expr(1)?;
                self.check(i, &value, element)?;
                self.need(")")?;
                e = Expr {
                    ty: "unknown".into(),
                    code: format!("tinsert({}, {})", e.code, value.code),
                };
                called = true;
            } else if e.ty.ends_with("[]") && member == "length" {
                e = Expr {
                    code: format!("getn({})", e.code),
                    ty: "number".into(),
                };
                called = false;
            } else if self.peek() == "(" {
                e = self.call(
                    pos,
                    &format!("{}:{member}", e.ty),
                    &format!("{}:{member}", e.code),
                )?;
                called = true;
            } else {
                let key = format!("{}.{member}", e.ty);
                let ty = self.field(pos, &key)?;
                e = Expr {
                    ty: ty.to_string(),
                    code: format!("{}.{member}", e.code),
                };
                called = false;
            }
        }
        if statement && !called {
            return Err(self.at(start, "E214", "此处需要函数调用或赋值"));
        }
        if !statement && called {
            if let Some((first, _)) = e.ty.split_once(',') {
                e.ty = first.into();
            }
            if e.ty == "unknown" {
                return Err(self.at(start, "E205", "该接口没有已知返回类型，请独立调用"));
            }
            e.code = format!("ra3ts_first({})", e.code);
        }
        if !guards.is_empty() {
            let cond = guards.join(" and ");
            if statement {
                e.code = format!("if {cond} then {} end", e.code);
            } else {
                e.code = format!("ra3ts_take(({cond} and {{{}}}) or {{}})", e.code);
                if !e.ty.split('|').any(|t| t == "nil") {
                    e.ty.push_str("|nil");
                }
            }
        }
        Ok(e)
    }
    fn call(&mut self, pos: usize, name: &str, callee: &str) -> R<Expr> {
        self.access(pos, name)?;
        if name.contains(':') {
            self.out.methods.insert(name.to_owned());
        }
        let sig = self
            .funcs
            .get(name)
            .cloned()
            .ok_or_else(|| self.at(pos, "E210", "未知函数，请先定义或查询 ra3ts api"))?;
        if self.pure && !sig.pure {
            return Err(self.at(pos, "E301", "纯函数和证明中禁止调用宿主接口"));
        }
        let effect_index = self.out.effects.len();
        if self.out.tracing && (sig.user || HOST.as_ref().is_ok_and(|h| h.contains_key(name))) {
            let mut row = self.at(pos, "", "");
            row["api"] = json!(name);
            row["execution"] = json!(if self.in_arrow {
                "callback"
            } else if self.returns.is_some() {
                "function"
            } else {
                "init"
            });
            row["loop"] = json!(!self.loops.is_empty());
            row["depth"] = json!(self.block_depth);
            row["caller"] = json!(self.caller);
            if sig.user {
                self.out.user_calls.push(row)
            } else {
                row["effects"] = inspect::effects(name);
                self.out.effects.push(row);
            }
        }
        let parameters = self
            .generic
            .functions
            .get(name)
            .cloned()
            .unwrap_or_default();
        let mut bindings = HashMap::new();
        if !parameters.is_empty() && self.peek() == "<" {
            bindings = self.type_arguments(&parameters)?;
        }
        self.need("(")?;
        let mut args = vec![];
        let first_arg = self.i;
        let mut first_callback = None;
        let mut sequence = None;
        let mut mapped = None;
        let rest = sig.args.last().and_then(|a| a.strip_prefix("..."));
        if !self.eat(")") {
            loop {
                let i = self.i;
                if let Some(param) = sig.args.get(args.len()) {
                    let hint = self.substitute(param.trim_end_matches('?'), &bindings);
                    self.hint_callback(&hint);
                }
                if let Some(element) = &sequence
                    && args.len() == 1
                {
                    self.expected.insert(
                        i,
                        Sig {
                            args: vec![String::clone(element)],
                            ret: "unknown".into(),
                            pure: false,
                            user: false,
                        },
                    );
                }
                if name == "EventSys.subscribe" && args.len() == 1 {
                    self.expected.insert(
                        i,
                        Sig {
                            args: vec!["MapEvent".into()],
                            ret: "unknown".into(),
                            pure: false,
                            user: false,
                        },
                    );
                }
                let e = self.expr(1)?;
                if let Some(range) = verify::SAFETY.get(name)
                    && range.arg == Some(args.len())
                {
                    let literal = e.code.parse::<f64>().ok().or_else(|| {
                        e.code
                            .strip_prefix("(- ")?
                            .strip_suffix(')')?
                            .parse::<f64>()
                            .ok()
                            .map(|v| -v)
                    });
                    if let Some(n) = literal
                        && (n.fract() != 0.0 || n < range.low as f64 || n > range.high as f64)
                    {
                        return Err(self.at(
                            i,
                            "E319",
                            &format!(
                                "{name} 的第 {} 个参数须为 {} 到 {} 之间的整数",
                                args.len() + 1,
                                range.low,
                                range.high
                            ),
                        ));
                    }
                }
                if args.is_empty() {
                    first_callback = self.funcs.get(&e.ty).cloned();
                    if matches!(name, "FP.map" | "FP.filter" | "FP.foreach") {
                        sequence =
                            e.ty.strip_suffix("[]")
                                .filter(|t| *t != "never")
                                .map(String::from);
                    }
                } else if let Some(element) = &sequence
                    && args.len() == 1
                    && let Some(callback) = self.funcs.get(&e.ty)
                {
                    if callback.args.len() != 1
                        || !(callback.args[0] == *element || callback.args[0] == "any")
                        || (name == "FP.filter" && callback.ret != "boolean")
                        || (name == "FP.map"
                            && (callback.ret == "unknown"
                                || callback.ret.split('|').any(|t| t == "nil")))
                    {
                        return Err(self.at(
                            i,
                            "E217",
                            "数组回调须接受一个元素，filter 需要 boolean，map 需要非空返回值",
                        ));
                    }
                    mapped = match name {
                        "FP.map" => Some(format!("{}[]", callback.ret)),
                        "FP.filter" => Some(format!("{element}[]")),
                        _ => None,
                    };
                }
                if let Some(t) = sig.args.get(args.len()).filter(|s| !s.starts_with("...")) {
                    let param = t.trim_end_matches('?');
                    if let (Some(expected), Some(actual)) =
                        (self.funcs.get(param), self.funcs.get(&e.ty))
                    {
                        for (formal, concrete) in expected
                            .args
                            .iter()
                            .chain([&expected.ret])
                            .zip(actual.args.iter().chain([&actual.ret]))
                        {
                            if parameters.contains(formal) && !concrete.contains('|') {
                                bindings
                                    .entry(formal.clone())
                                    .or_insert_with(|| concrete.clone());
                            }
                        }
                    }
                    for key in &parameters {
                        if let Some(suffix) = param.strip_prefix(key)
                            && let Some(actual) = e.ty.strip_suffix(suffix)
                            && !actual.contains('|')
                        {
                            bindings.entry(key.clone()).or_insert_with(|| actual.into());
                        }
                    }
                    let want = self.substitute(param, &bindings);
                    self.check(i, &e, &want)?;
                    self.check_resource(i, &e, &want, name, args.len())?;
                } else if let Some(element) = rest.filter(|t| !t.is_empty()) {
                    self.check(i, &e, element)?;
                }
                if let Some(callback) = self
                    .arrow_signatures
                    .get(&i)
                    .or_else(|| self.funcs.get(&e.ty))
                    .or_else(|| self.funcs.get(self.t[i].0))
                    && name == "EventSys.subscribe"
                    && args.len() == 1
                    && (callback.args != ["MapEvent"] && callback.args != ["table"]
                        || callback.ret != "unknown")
                {
                    return Err(self.at(i, "E217", "事件回调需要签名 (event: MapEvent): void"));
                }
                args.push(e.code);
                if self.eat(")") {
                    break;
                }
                self.need(",")?;
            }
        }
        let required = sig
            .args
            .iter()
            .take_while(|s| !s.starts_with("...") && !s.ends_with('?'))
            .count();
        if matches!(
            name,
            "EventSys.subscribe" | "EventSys.take_over_engine_event" | "EventSys.emit"
        ) && let Some(row) = self.out.effects.get_mut(effect_index)
            && row["api"] == name
            && args.len() >= 2
        {
            row["event"] = json!(args[0]);
            if name == "EventSys.take_over_engine_event" {
                row["enable"] = json!(args[1]);
            }
            if name == "EventSys.subscribe"
                && let Some(handler) = args[1].strip_prefix("cts_")
            {
                row["handler"] = json!(handler);
            }
        }
        if args.len() < required || (rest.is_none() && args.len() > sig.args.len()) {
            return Err(self.at(
                pos,
                "E211",
                &format!("请按签名 {name}({}) 传参", sig.args.join(", ")),
            ));
        }
        if matches!(
            name,
            "SchedulerModule.delay_call" | "SchedulerModule.call_every_x_frame"
        ) && args.last().is_some_and(|s| s == "nil")
            && let Some(callback) = first_callback
                .as_ref()
                .or_else(|| self.arrow_signatures.get(&first_arg))
                .or_else(|| {
                    args.first()
                        .and_then(|a| a.strip_prefix("cts_"))
                        .and_then(|n| self.funcs.get(n))
                })
            && (!callback.args.is_empty() || callback.ret != "unknown")
        {
            return Err(self.at(pos, "E217", "未提供调度参数时回调签名应为 (): void"));
        }
        if parameters.len() != bindings.len() {
            return Err(self.at(pos, "E255", "无法推断泛型参数，请显式提供类型实参"));
        }
        let ret = mapped.unwrap_or_else(|| self.substitute(&sig.ret, &bindings));
        let target = self.private.get(name).cloned().unwrap_or_else(|| {
            if sig.user {
                format!("cts_{callee}")
            } else {
                callee.into()
            }
        });
        Ok(Expr {
            code: format!("{target}({})", args.join(", ")),
            ty: ret,
        })
    }
    fn rest_type(&mut self) -> R<(String, String)> {
        let pos = self.i;
        let array = self.ty()?;
        let element = array
            .strip_suffix("[]")
            .filter(|e| !e.contains('|') && *e != "nil")
            .ok_or_else(|| self.at(pos, "E244", "剩余参数必须是数组类型并放在参数列表末尾"))?;
        let sig = if element == "any" {
            "...".to_owned()
        } else {
            format!("...{element}")
        };
        self.need(")")?;
        Ok((array, sig))
    }
    fn register_function(&mut self, pos: usize, name: &str) {
        let at = self.t[pos].1;
        let contract =
            self.out.checks.iter().find(|c| {
                c["contractOffset"].as_u64() == Some(at as u64) && c["status"] == "proved"
            });
        let line = self.src[..at].matches('\n').count() + 1;
        self.out
            .functions
            .insert(at, json!({"name":name,"line":line,"covered":contract.is_some(),"requires":contract.is_some_and(|v|v["requiresCount"]!=0),"ensures":contract.is_some_and(|v|v["ensuresCount"]!=0),"invariant":contract.is_some_and(|v|v["invariantCount"]!=0)}));
    }
    fn procedure(&mut self, namespace: Option<&str>, class: Option<&str>) -> R<()> {
        let pos = self.i;
        let id = self.id()?;
        let constructor = class.is_some() && id == "constructor";
        let name = match (class, namespace) {
            (Some(c), _) => format!("{c}:{id}"),
            (_, Some(ns)) => format!("{ns}.{id}"),
            _ => id.into(),
        };
        if self.funcs.contains_key(&name) || self.vars.contains_key(&name) {
            return Err(self.at(pos, "E204", "名称重复"));
        }
        self.register_function(pos, &name);
        let old_scope = self.generic.scope.clone();
        if self.peek() == "<" {
            let params = self.type_parameters()?;
            self.generic.functions.insert(name.clone(), params);
        }
        let saved = self.vars.clone();
        let mut params = Vec::new();
        let mut types = Vec::new();
        let mut defaults = String::new();
        let mut optional_seen = false;
        self.need("(")?;
        if !self.eat(")") {
            loop {
                if self.eat(".") {
                    self.need(".")?;
                    self.need(".")?;
                    let k = self.id()?;
                    if self.vars.contains_key(k) || self.funcs.contains_key(k) {
                        return Err(self.err("E204", "剩余参数名称重复"));
                    }
                    self.need(":")?;
                    let (ty, sig) = self.rest_type()?;
                    self.vars.insert(
                        k.into(),
                        Expr {
                            code: "arg".into(),
                            ty,
                        },
                    );
                    params.push("...".into());
                    types.push(sig);
                    break;
                }
                let k = self.id()?;
                let optional = self.eat("?");
                self.need(":")?;
                let mut ty = self.ty()?;
                let default = self.eat("=");
                if default && optional {
                    return Err(self.err("E224", "可选参数与默认值只需指定一项"));
                }
                if optional_seen && !optional && !default {
                    return Err(self.err("E224", "必填参数须在可选参数之前"));
                }
                optional_seen |= optional || default;
                if optional && !ty.split('|').any(|t| t == "nil") {
                    ty.push_str("|nil");
                }
                if default {
                    let i = self.i;
                    let e = self.expr(1)?;
                    self.check(i, &e, &ty)?;
                    defaults.push_str(&format!("if p_{k} == nil then p_{k} = {} end\n", e.code));
                }
                let code = format!("p_{k}");
                if self.vars.contains_key(k) || self.funcs.contains_key(k) {
                    return Err(self.err("E204", "参数名重复或遮蔽全局名称"));
                }
                self.vars.insert(
                    k.into(),
                    Expr {
                        code: code.clone(),
                        ty: ty.clone(),
                    },
                );
                params.push(code);
                if default {
                    ty.push_str("|nil");
                }
                if optional || default {
                    ty.push('?');
                }
                types.push(ty);
                if self.eat(")") {
                    break;
                }
                self.need(",")?;
            }
        }
        let ret = if constructor {
            "void".into()
        } else {
            self.need(":")?;
            if self.eat("void") {
                "void".into()
            } else {
                self.result_type()?
            }
        };
        if !constructor {
            self.returns = Some(ret.clone());
        }
        // A procedure may call itself. Pure proof functions remain non-recursive.
        let result: String = if constructor {
            class.unwrap().into()
        } else {
            ret.clone()
        };
        self.funcs.insert(
            name.clone(),
            Sig {
                args: types,
                ret: if result == "void" {
                    "unknown".into()
                } else {
                    result
                },
                pure: false,
                user: namespace.is_none() && class.is_none(),
            },
        );
        let guard = self
            .guards
            .get(&self.t[self.i].1)
            .cloned()
            .unwrap_or_default();
        let previous = std::mem::replace(&mut self.caller, name.clone());
        let mut body = defaults + &guard + &self.block()?;
        self.caller = previous;
        if ret != "void" && !self.returned {
            return Err(self.at(pos, "E215", "函数存在未返回结果的路径"));
        }
        self.returned = false;
        self.returns = None;
        self.vars = saved;
        self.generic.scope = old_scope;
        let target = match (class, namespace) {
            (Some(c), _) if constructor => {
                body =
                    format!("local self = {{}}\nsettag(self, ra3ts_tag_{c})\n{body}return self\n");
                format!("ra3ts_new_{c}")
            }
            (Some(c), _) => format!("ra3ts_class_{c}:{id}"),
            (_, Some(_)) => self
                .private
                .get(&name)
                .cloned()
                .unwrap_or_else(|| name.clone()),
            _ => self
                .private
                .get(&name)
                .cloned()
                .unwrap_or_else(|| format!("cts_{name}")),
        };
        self.out.init.push_str(&format!(
            "function {target}({})\n{body}end\n",
            params.join(", ")
        ));
        Ok(())
    }
    fn function(&mut self, proof: bool) -> R<()> {
        let pos = self.i;
        let name = self.id()?;
        if !proof {
            self.register_function(pos, name);
        }
        if self.funcs.contains_key(name) || self.vars.contains_key(name) {
            return Err(self.at(pos, "E204", "名称重复，请重命名"));
        }
        let saved = std::mem::take(&mut self.vars);
        self.pure = true;
        self.need("(")?;
        let mut params = vec![];
        let mut types = vec![];
        if !self.eat(")") {
            loop {
                let k = self.id()?;
                self.need(":")?;
                let ty = self.ty()?;
                if proof && (ty != "boolean" || params.len() >= 12) {
                    return Err(self.err("E302", "证明最多支持 12 个 boolean 参数"));
                }
                let code = format!("p_{k}");
                if self
                    .vars
                    .insert(
                        k.into(),
                        Expr {
                            code: code.clone(),
                            ty: ty.clone(),
                        },
                    )
                    .is_some()
                {
                    return Err(self.err("E204", "参数名重复"));
                }
                params.push(code);
                types.push(ty);
                if self.eat(")") {
                    break;
                }
                self.need(",")?;
            }
        }
        let ret = if proof {
            "boolean".into()
        } else {
            self.need(":")?;
            if self.peek() == "void" {
                return Err(self.err("E101", "过程需要语句块"));
            }
            self.ty()?
        };
        self.need("{")?;
        self.need("return")?;
        let i = self.i;
        let e = self.expr(1)?;
        self.check(i, &e, &ret)?;
        self.need(";")?;
        self.need("}")?;
        self.vars = saved;
        self.pure = false;
        let def = format!(
            "function cts_{name}({})\n  return {}\nend\n",
            params.join(", "),
            e.code
        );
        if proof {
            let vm = Vm::new();
            if !vm.run(&format!("{FIRST}{BOOL}{CHOICE}{}{def}", self.defs)) {
                return Err(self.at(pos, "E401", "Lua 4 无法加载证明"));
            }
            for mask in 0..1usize << params.len() {
                let args: Vec<_> = (0..params.len())
                    .map(|j| {
                        if mask & (1 << j) == 0 {
                            "false"
                        } else {
                            "true"
                        }
                    })
                    .collect();
                if !vm.truth(&format!("return cts_{name}({})", args.join(","))) {
                    return Err(self.at(
                        pos,
                        "E303",
                        &format!("证明失败 {name}({})，按声明顺序检查反例", args.join(", ")),
                    ));
                }
                self.out.cases += 1;
            }
        } else {
            self.funcs.insert(
                name.into(),
                Sig {
                    args: types,
                    ret,
                    pure: true,
                    user: true,
                },
            );
            self.defs.push_str(&def);
            if self.out.tracing {
                let (header, tail) = def.split_once('\n').unwrap();
                self.out.init.push_str(header);
                self.out.init.push('\n');
                self.out.init.push_str(&mapping::mark(i - 1, tail));
            } else {
                self.out.init.push_str(&def);
            }
        }
        Ok(())
    }
    fn block(&mut self) -> R<String> {
        self.block_depth += 1;
        self.enter()?;
        self.need("{")?;
        self.returned = false;
        let scope = self.vars.clone();
        let mut code = String::new();
        while !self.eat("}") {
            if self.returned {
                return Err(self.err("E216", "return 后存在不可达语句"));
            }
            if self.peek().is_empty() {
                return Err(self.err("E101", "请补齐 }"));
            }
            let origin = self.i;
            let stmt = self.statement()?;
            if self.out.tracing {
                code.push_str(&mapping::mark(origin, &stmt));
            } else {
                code.push_str(&stmt);
            }
        }
        self.vars = scope;
        self.block_depth -= 1;
        self.depth -= 1;
        Ok(code)
    }
    fn statement(&mut self) -> R<String> {
        if self.peek() == "{" {
            let body = self.block()?;
            return Ok(format!("do\n{body}end\n"));
        }
        if self.eat("switch") {
            return self.switch_stmt();
        }
        if self.eat("do") {
            return self.post_test_loop();
        }
        if self.eat("for") {
            return self.loop_body(true);
        }
        if self.eat("while") {
            return self.loop_body(false);
        }
        if matches!(self.peek(), "break" | "continue") {
            if let Some(&(id, depth)) = self.switches.last()
                && depth == self.loops.len()
            {
                if self.eat("break") {
                    self.need(";")?;
                    return Ok("do break end\n".into());
                }
                if depth > 0 {
                    self.need("continue")?;
                    self.need(";")?;
                    return Ok(format!("do next{id}=true break end\n"));
                }
            }
            let index = *self
                .loops
                .last()
                .ok_or_else(|| self.err("E232", "break 和 continue 只能在循环中使用"))?;
            let stop = self.peek() == "break";
            self.i += 1;
            self.need(";")?;
            return Ok(if stop {
                format!("do stop{index} = true break end\n")
            } else {
                "do break end\n".into()
            });
        }
        if self.eat("return") {
            let ty = self
                .returns
                .clone()
                .ok_or_else(|| self.err("E215", "只能在函数内返回"))?;
            let mut code = String::from("return");
            if ty == "#infer" {
                if self.peek() == ";" {
                    self.returns = Some("void".into());
                } else {
                    let e = self.expr(1)?;
                    self.returns = Some(e.ty);
                    code.push(' ');
                    code.push_str(&e.code);
                }
            } else if ty != "void" {
                code.push(' ');
                code.push_str(&self.return_values(&ty)?);
            }
            self.need(";")?;
            self.returned = true;
            return Ok(code + "\n");
        }
        if self.eat("if") {
            self.need("(")?;
            let start = self.i;
            let e = self.expr(1)?;
            let end = self.i;
            let guard = self.narrow(start, end);
            self.need(")")?;
            let mut s = format!("if {} then\n{}", e.code, self.block()?);
            let positive = self.vars.clone();
            self.vars.extend(guard);
            let original = self.vars.clone();
            self.inverse_guard(start, end);
            let negative = self.vars.clone();
            let then_returns = self.returned;
            self.returned = false;
            if self.eat("else") {
                s.push_str("else\n");
                s.push_str(&if self.peek() == "if" {
                    self.statement()?
                } else {
                    self.block()?
                })
            }
            self.vars = match (then_returns, self.returned) {
                (true, false) => negative,
                (false, true) => positive,
                _ => original,
            };
            self.returned &= then_returns;
            s.push_str("end\n");
            return Ok(s);
        }
        let immutable = self.peek() == "const";
        let decl = self.eat("let") || self.eat("const");
        if decl && self.eat("[") {
            return self.destructure(immutable);
        }
        let pos = self.i;
        let name = self.name()?;
        let code = if decl {
            if name.contains('.') || self.vars.contains_key(&name) || self.funcs.contains_key(&name)
            {
                return Err(self.at(pos, "E204", "请使用当前作用域中未占用的变量名"));
            }
            let ty = if self.eat(":") {
                Some(self.ty()?)
            } else {
                None
            };
            self.need("=")?;
            let i = self.i;
            if let Some(t) = ty.as_deref() {
                self.hint_callback(t);
            }
            let e = self.expr(1)?;
            if let Some(t) = ty.as_deref() {
                self.check(i, &e, t)?;
                self.check_resource(i, &e, t, "", 0)?;
            }
            let (prefix, v) = if self.depth > 0 {
                self.locals += 1;
                ("local ", format!("v{}_{}", self.locals, name))
            } else {
                ("", format!("cts_{name}"))
            };
            self.vars.insert(
                name,
                Expr {
                    code: v.clone(),
                    ty: ty.unwrap_or(e.ty),
                },
            );
            if immutable {
                self.constants.insert(v.clone());
            }
            format!("{prefix}{v} = {}", e.code)
        } else if self.eat("[") {
            let base = self.assignment(pos, &name)?;
            if let Some(element) = base.ty.strip_suffix("[]") {
                self.array_write(&base, element)?
            } else {
                let target = self.index(base)?;
                self.need("=")?;
                let i = self.i;
                let value = self.expr(1)?;
                self.check(i, &value, &target.ty)?;
                self.check_resource(i, &value, &target.ty, "", 0)?;
                format!("{} = {}", target.code, value.code)
            }
        } else if matches!(
            self.peek(),
            "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "++" | "--"
        ) {
            self.update(pos, &name)?
        } else {
            self.i = pos;
            self.reference(true)?.code
        };
        self.need(";")?;
        Ok(code + "\n")
    }
}

#[cfg(test)]
const LEGACY_LIBRARY: &[(&str, &str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/library.rs"));
pub type Script = (&'static str, &'static str, &'static [u8]);
const MIGRATIONS: &[(&str, &str, &str)] = include!(concat!(env!("OUT_DIR"), "/migrations.rs"));
pub mod inspect;
mod linker;
pub use linker::{library, library_for, link_with_stats};
pub fn library_status() -> R<Value> {
    let scripts: Vec<_> = library()?
        .into_iter()
        .map(|(phase, path, _)| json!({"phase":phase,"path":path,"source":"ra3ts"}))
        .collect();
    Ok(json!({"ra3ts":scripts.len(),"lua":0,"scripts":scripts}))
}
/// Compile first, then run in an isolated RA3 Lua 4 state with a small offline host.
pub fn simulate(src: &str, frames: usize) -> R<()> {
    run_program(&compile(src)?, frames)
}
pub fn run_program(p: &Program, frames: usize) -> R<()> {
    execute(p, frames, false)
}
pub fn verify_program(p: &Program, frames: usize) -> R<()> {
    execute(p, frames, true)
}
fn execute(p: &Program, frames: usize, quiet: bool) -> R<()> {
    let vm = Vm::new();
    let scripts = library_for(p)?;
    if quiet && !vm.run("function print(...) end function _ALERT(...) end") {
        return Err(json!({"code":"E501","stage":"verify"}));
    }
    if !vm.run(include_str!("../tools/mock.lua")) {
        return Err(json!({"code":"E501","stage":"mock"}));
    }
    let run = |path: &str, chunk: &str, tick: usize| -> R<()> {
        if !vm.run(chunk) {
            return Err(
                json!({"code":if tick==0{"E501"}else{"E502"},"stage":path,"frame":tick,"message":"Lua 执行失败，请检查断言、循环和未模拟的游戏函数"}),
            );
        }
        Ok(())
    };
    // Initialization happens once, then periodic scripts follow manifest order.
    for tick in 0..=frames {
        run("host", &format!("mock_frame = {tick}"), tick)?;
        for (phase, path, bytes) in &scripts {
            let phase = *phase;
            if (tick == 0 && phase == "once") || (tick > 0 && phase == "frame") {
                run(path, bytes, tick)?;
            }
        }
        if tick == 0 {
            run("init.lua", &p.init, tick)?
        } else {
            run("frame.lua", &p.frame, tick)?
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod proof_tests;
