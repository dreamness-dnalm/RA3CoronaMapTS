//! Symbolic checking for a deliberately closed subset. Unmodelled constructs fail closed.
use super::*;
use crate::solver::Solver;
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Int,
    Num,
    Bool,
    Array,
    Nil,
}
use Kind::*;
#[derive(Clone)]
struct Term {
    k: Kind,
    s: String,
    present: Option<String>,
}
impl Term {
    fn new(k: Kind, s: impl Into<String>) -> Self {
        Self {
            k,
            s: s.into(),
            present: None,
        }
    }
    fn float(&self) -> String {
        if self.k == Num {
            return self.s.clone();
        }
        if let Ok(n) = self.s.parse::<f64>() {
            return fp(n);
        }
        format!("((_ to_fp 11 53) RNE ((_ int_to_bv 64) {}))", self.s)
    }
}
fn fp(n: f64) -> String {
    format!("((_ to_fp 11 53) #x{:016x})", n.to_bits())
}
fn bounded(s: &str) -> String {
    format!("(and (<= (- 9007199254740991) {s}) (<= {s} 9007199254740991))")
}
fn finite(s: &str) -> String {
    format!("(and (not (fp.isInfinite {s})) (not (fp.isNaN {s})))")
}
#[derive(Default, Clone)]
struct State {
    env: BTreeMap<String, Term>,
    path: Vec<String>,
    done: bool,
}
pub(super) struct Range {
    pub arg: Option<usize>,
    pub low: i64,
    pub high: i64,
}
pub(super) static SAFETY: LazyLock<HashMap<&str, Range>> = LazyLock::new(|| {
    include_str!("../stdlib/safety.txt")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| {
            let mut parts = line.split_whitespace();
            let key = parts.next().unwrap();
            let index = parts.next().unwrap();
            (
                key,
                Range {
                    arg: if index == "result" {
                        None
                    } else {
                        Some(index.parse().unwrap())
                    },
                    low: parts.next().unwrap().parse().unwrap(),
                    high: parts.next().unwrap().parse().unwrap(),
                },
            )
        })
        .collect()
});
type Span = (usize, usize);
#[derive(Clone, Default)]
struct Contract {
    params: Vec<(String, Kind, bool)>,
    pre: Vec<Span>,
    post: Vec<Span>,
    body: Span,
    ret: Option<Kind>,
}
struct Check<'p, 'a> {
    p: &'p Parser<'a>,
    i: usize,
    solver: Solver,
    functions: &'p HashMap<String, Contract>,
    calls: usize,
    assumptions: std::collections::BTreeSet<String>,
    spec: bool,
    depth: usize,
    reads: std::collections::HashSet<usize>,
}
impl<'p, 'a> Check<'p, 'a> {
    fn token(&self, i: usize) -> &'a str {
        self.p.t.get(i).map_or("", |t| t.0)
    }
    fn peek(&self) -> &'a str {
        self.token(self.i)
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.peek() == s {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn err(&self, msg: &str) -> Value {
        self.p.at(self.i.min(self.p.t.len() - 1), "E312", msg)
    }
    fn need(&mut self, s: &str) -> R<()> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(self.err(&format!("证明子集需要 {s}")))
        }
    }
    fn name(&mut self) -> R<String> {
        let mut n = self.peek().to_owned();
        if !n.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
            return Err(self.err("需要变量名"));
        }
        self.i += 1;
        if n == "this" {
            self.need(".")?;
            n.push('.');
            n.push_str(self.peek());
            self.i += 1;
        }
        Ok(n)
    }
    fn fresh(&mut self, st: &mut State, name: &str, k: Kind, optional: bool) -> Term {
        let sort = match k {
            Bool => "Bool",
            Num => "Float64",
            Array => "(Array Int Int)",
            _ => "Int",
        };
        let s = self.solver.fresh(name, sort);
        match k {
            Int => st.path.push(bounded(&s)),
            Num => st.path.push(finite(&s)),
            Array => {
                let len = self.solver.fresh(&format!("{name}.length"), "Int");
                st.path
                    .push(format!("(and (<= 0 {len}) (<= {len} 2147483647))"));
                st.env.insert(format!("{s}.length"), Term::new(Int, len));
            }
            _ => {}
        }
        let present = optional.then(|| self.solver.fresh(&format!("{name} != nil"), "Bool"));
        Term { k, s, present }
    }
    fn check(&mut self, st: &State, at: usize, goal: &str, code: &str, why: &str) -> R<()> {
        self.solver.query(self.p, at, &st.path, goal, code, why)
    }
    fn defined(&mut self, st: &State, v: &Term, at: usize) -> R<()> {
        if v.k == Nil {
            return Err(self.p.at(at, "E317", "不允许对 nil 进行此操作"));
        }
        if let Some(test) = &v.present {
            self.check(st, at, test, "E317", "存在空值路径，请先判空")?;
        }
        Ok(())
    }
    fn condition(&mut self, st: &State, v: &Term, at: usize) -> R<String> {
        if v.k != Bool {
            return Err(self.p.at(at, "E312", "证明条件须为 boolean"));
        }
        self.defined(st, v, at)?;
        Ok(v.s.clone())
    }
    fn binary(&mut self, st: &State, at: usize, op: &str, a: Term, b: Term) -> R<Term> {
        if matches!(op, "==" | "===" | "!=" | "!==") && (a.k == Nil || b.k == Nil) {
            let v = if a.k == Nil { b } else { a };
            let yes = v.present.unwrap_or_else(|| (v.k != Nil).to_string());
            return Ok(Term::new(
                Bool,
                if op.starts_with('!') {
                    yes
                } else {
                    format!("(not {yes})")
                },
            ));
        }
        self.defined(st, &a, at)?;
        self.defined(st, &b, at)?;
        if a.s.len() + b.s.len() > 120000 {
            return Err(self.err("符号表达式过大"));
        }
        let float = a.k == Num || b.k == Num || op == "/";
        let (x, y) = if float {
            (a.float(), b.float())
        } else {
            (a.s, b.s)
        };
        let numeric = matches!(a.k, Num | Int) && matches!(b.k, Num | Int);
        let mut k = Bool;
        let s = match op {
            "&&" | "||" | "implies" if a.k == Bool && b.k == Bool => {
                let f = match op {
                    "&&" => "and",
                    "||" => "or",
                    _ => "=>",
                };
                format!("({f} {x} {y})")
            }
            "==" | "===" | "!=" | "!==" if numeric || a.k == Bool && b.k == Bool => {
                let eq = if float { "fp.eq" } else { "=" };
                let s = format!("({eq} {x} {y})");
                if op.starts_with('!') {
                    format!("(not {s})")
                } else {
                    s
                }
            }
            "<" | "<=" | ">" | ">=" if numeric => {
                let f = if float {
                    match op {
                        "<" => "fp.lt",
                        "<=" => "fp.leq",
                        ">" => "fp.gt",
                        _ => "fp.geq",
                    }
                } else {
                    op
                };
                format!("({f} {x} {y})")
            }
            "+" | "-" | "*" | "/" | "%" if numeric => {
                if op == "/" || op == "%" {
                    let safe = if float {
                        format!("(not (fp.isZero {y}))")
                    } else {
                        format!("(distinct {y} 0)")
                    };
                    self.check(st, at, &safe, "E315", "除数可能为零")?;
                }
                if float {
                    k = Num;
                    let f = match op {
                        "+" => "add",
                        "-" => "sub",
                        "*" => "mul",
                        "/" => "div",
                        _ => return Err(self.err("暂不支持浮点余数证明")),
                    };
                    format!("(fp.{f} RNE {x} {y})")
                } else {
                    k = Int;
                    if op == "%" {
                        format!("(ite (< {x} 0) (- (mod (- {x}) {y})) (mod {x} {y}))")
                    } else {
                        format!("({op} {x} {y})")
                    }
                }
            }
            _ => return Err(self.p.at(at, "E312", "证明中运算符与操作数类型不匹配")),
        };
        if k == Int {
            self.check(
                st,
                at,
                &bounded(&s),
                "E318",
                "可能超出 Lua 双精度的精确整数范围",
            )?;
        }
        if k == Num {
            self.check(st, at, &finite(&s), "E318", "浮点结果可能非有限")?;
        }
        Ok(Term::new(k, s))
    }

    fn expression(&mut self, st: &mut State, min: u8) -> R<Term> {
        self.depth += 1;
        if self.depth > 48 {
            return Err(self.err("证明表达式过深"));
        }
        let at = self.i;
        let tok = self.peek();
        let mut a = if self.eat("[") {
            let mut array = "((as const (Array Int Int)) 0)".to_string();
            let mut n = 0;
            while !self.eat("]") {
                if n >= 512 {
                    return Err(self.err("证明数组字面量最多 512 个元素"));
                }
                let value = self.expression(st, 1)?;
                let v = self.coerce(st, value, Int, at)?;
                array = format!("(store {array} {n} {})", v.s);
                n += 1;
                if self.eat("]") {
                    break;
                }
                self.need(",")?;
            }
            // Distinguish identical SMT arrays that have different Lua lengths.
            let symbol = self.solver.fresh("literal", "(Array Int Int)");
            st.path.push(format!("(= {symbol} {array})"));
            st.env
                .insert(format!("{symbol}.length"), Term::new(Int, n.to_string()));
            Term::new(Array, symbol)
        } else if self.eat("(") {
            let v = self.expression(st, 1)?;
            self.need(")")?;
            v
        } else if self.eat("!") {
            let v = self.expression(st, 8)?;
            let s = self.condition(st, &v, at)?;
            Term::new(Bool, format!("(not {s})"))
        } else if self.eat("-") {
            let v = self.expression(st, 8)?;
            self.binary(st, at, "-", Term::new(Int, "0"), v)?
        } else if self.eat("true") || self.eat("false") {
            Term::new(Bool, tok)
        } else if self.eat("nil") {
            Term::new(Nil, "nil")
        } else if tok.starts_with(|c: char| c.is_ascii_digit()) {
            self.i += 1;
            if tok.contains('.') {
                let n = tok.parse::<f64>().map_err(|_| self.err("数字无效"))?;
                if !n.is_finite() {
                    return Err(self.err("数字溢出"));
                }
                Term::new(Num, fp(n))
            } else {
                let n = tok
                    .parse::<u64>()
                    .ok()
                    .filter(|v| *v <= 9007199254740991)
                    .ok_or_else(|| self.err("整数超出精确范围"))?;
                Term::new(Int, n.to_string())
            }
        } else {
            let name = self.name()?;
            if name == "old" && self.spec && self.eat("(") {
                let field = self.name()?;
                self.need(")")?;
                st.env
                    .get(&format!("#old:{field}"))
                    .cloned()
                    .ok_or_else(|| {
                        self.p
                            .at(at, "E312", "old 仅可在后置条件中读取入口参数或字段")
                    })?
            } else if self.eat("(") {
                let mut args = vec![];
                if !self.eat(")") {
                    loop {
                        args.push(self.expression(st, 1)?);
                        if self.eat(")") {
                            break;
                        }
                        self.need(",")?;
                    }
                }
                if let Some(spec) = SAFETY.get(name.as_str())
                    && spec.arg.is_none()
                    && args.is_empty()
                {
                    if self.spec {
                        return Err(self.err("命题或契约不能直接调用引擎"));
                    }
                    let frame = self.fresh(st, &name, Int, false);
                    st.path.push(format!(
                        "(and (<= {} {}) (<= {} {}))",
                        spec.low, frame.s, frame.s, spec.high
                    ));
                    self.assumptions
                        .insert(format!("{} <= {}() <= {}", spec.low, name, spec.high));
                    frame
                } else {
                    self.invoke(st, at, &name, args)?
                }
            } else {
                let value = st
                    .env
                    .get(&name)
                    .cloned()
                    .ok_or_else(|| self.p.at(at, "E312", &format!("未建模的变量 {name}")))?;
                if value.k == Array && (self.peek() == "[" || self.peek() == ".") {
                    self.defined(st, &value, at)?;
                    let len = st
                        .env
                        .get(&format!("{}.length", value.s))
                        .cloned()
                        .ok_or_else(|| self.err("请直接对有已知长度的数组参数进行索引"))?;
                    if self.eat(".") {
                        self.need("length")?;
                        len
                    } else {
                        self.reads.insert(self.p.t[self.i].1);
                        self.need("[")?;
                        let idx = self.expression(st, 1)?;
                        self.need("]")?;
                        self.defined(st, &idx, at)?;
                        if idx.k != Int {
                            return Err(self.err("数组下标必须是 int"));
                        }
                        self.check(
                            st,
                            at,
                            &format!("(and (<= 0 {0}) (< {0} {1}))", idx.s, len.s),
                            "E316",
                            "数组下标可能越界",
                        )?;
                        let item = format!("(select {} {})", value.s, idx.s);
                        st.path.push(bounded(&item));
                        Term::new(Int, item)
                    }
                } else {
                    value
                }
            }
        };
        loop {
            let op = self.peek();
            let prec = match op {
                "implies" => 1,
                "||" => 2,
                "&&" => 3,
                "==" | "===" | "!=" | "!==" => 4,
                "<" | ">" | "<=" | ">=" => 5,
                "+" | "-" => 6,
                "*" | "/" | "%" => 7,
                _ => break,
            };
            if prec < min {
                break;
            }
            let at = self.i;
            self.i += 1;
            let mut branch = st.clone();
            if matches!(op, "&&" | "||" | "implies") {
                let cond = self.condition(st, &a, at)?;
                branch.path.push(if op == "||" {
                    format!("(not {cond})")
                } else {
                    cond
                });
            }
            let b = self.expression(&mut branch, prec + 1)?;
            a = self.binary(&branch, at, op, a, b)?;
        }
        if min == 1 && self.eat("?") {
            let cond = self.condition(st, &a, at)?;
            let mut left = st.clone();
            left.path.push(cond.clone());
            let x = self.expression(&mut left, 1)?;
            self.defined(&left, &x, at)?;
            self.need(":")?;
            let mut right = st.clone();
            right.path.push(format!("(not {cond})"));
            let y = self.expression(&mut right, 1)?;
            self.defined(&right, &y, at)?;
            a = if x.k == y.k {
                Term::new(x.k, format!("(ite {cond} {} {})", x.s, y.s))
            } else if matches!((x.k, y.k), (Num, Int) | (Int, Num)) {
                Term::new(Num, format!("(ite {cond} {} {})", x.float(), y.float()))
            } else {
                return Err(self.err("三元分支类型不兼容"));
            };
        }
        self.depth -= 1;
        Ok(a)
    }

    fn span(&mut self, st: &mut State, (start, end): Span) -> R<Term> {
        let saved = self.i;
        self.i = start;
        let term = self.expression(st, 1)?;
        if self.i != end {
            return Err(self.err("此表达式不在验证子集中"));
        }
        self.i = saved;
        Ok(term)
    }
    fn predicates(
        &mut self,
        st: &mut State,
        spans: &[Span],
        assume: bool,
        code: &str,
        msg: &str,
    ) -> R<()> {
        for &range in spans {
            let old = self.spec;
            self.spec = true;
            let term = self.span(st, range)?;
            self.spec = old;
            let cond = self.condition(st, &term, range.0)?;
            if !assume {
                self.check(st, range.0, &cond, code, msg)?;
            }
            st.path.push(cond);
        }
        Ok(())
    }
    fn coerce(&mut self, st: &State, v: Term, k: Kind, at: usize) -> R<Term> {
        self.defined(st, &v, at)?;
        if v.k == k {
            return Ok(Term::new(k, v.s));
        }
        if k == Num && v.k == Int {
            return Ok(Term::new(Num, v.float()));
        }
        Err(self
            .p
            .at(at, "E312", "契约类型不匹配，int 仅接受精确整数运算"))
    }
    fn invoke(&mut self, st: &State, at: usize, name: &str, args: Vec<Term>) -> R<Term> {
        let c = self
            .functions
            .get(name)
            .cloned()
            .ok_or_else(|| self.p.at(at, "E312", "仅允许调用此前已验证的纯函数"))?;
        if self.p.t[c.body.0..c.body.1].iter().any(|t| t.0 == "while") {
            return Err(self.err("循环函数不能内联到证明表达式"));
        }
        if self.calls >= 16 || args.len() != c.params.len() {
            return Err(self.err("调用层数或参数数量不符合契约"));
        }
        let mut inner = State {
            path: st.path.clone(),
            ..Default::default()
        };
        for ((key, k, optional), arg) in c.params.iter().zip(args) {
            if *optional || *k == Array {
                return Err(self.err("内联调用暂限非空标量"));
            }
            let v = self.coerce(st, arg, *k, at)?;
            inner.env.insert(key.clone(), v);
        }
        for &pre in &c.pre {
            let term = self.span(&mut inner, pre)?;
            let cond = self.condition(&inner, &term, pre.0)?;
            self.check(
                &inner,
                at,
                &cond,
                "E313",
                &format!("调用 {name} 不能保证 requires"),
            )?;
            inner.path.push(cond);
        }
        let ret = c
            .ret
            .ok_or_else(|| self.err("无返回值的过程不能用于证明"))?;
        self.calls += 1;
        let saved = self.i;
        let paths = self.block(vec![inner], c.body)?;
        self.i = saved;
        self.calls -= 1;
        let mut value = None;
        for path in paths {
            let v = path
                .env
                .get("result")
                .cloned()
                .ok_or_else(|| self.err("函数未返回结果"))?;
            let v = self.coerce(&path, v, ret, at)?;
            let s = if let Some(other) = value {
                format!("(ite (and true {}) {} {other})", path.path.join(" "), v.s)
            } else {
                v.s
            };
            value = Some(s);
        }
        Ok(Term::new(
            ret,
            value.ok_or_else(|| self.err("缺少可验证的返回值"))?,
        ))
    }
    fn group(&mut self, open: &str, close: &str) -> R<Span> {
        self.need(open)?;
        let start = self.i;
        let mut depth = 1;
        while depth > 0 {
            if self.peek().is_empty() {
                return Err(self.err("未闭合的证明块"));
            }
            if self.peek() == open {
                depth += 1;
            } else if self.peek() == close {
                depth -= 1;
            }
            self.i += 1;
        }
        Ok((start, self.i - 1))
    }
    fn clause(&mut self) -> R<Span> {
        let start = self.i;
        while !self.eat(";") {
            if matches!(self.peek(), "" | "{" | "}") {
                return Err(self.err("契约表达式后需要分号"));
            }
            self.i += 1;
        }
        Ok((start, self.i - 1))
    }
    fn kind(&mut self) -> R<Kind> {
        if self.eat("int") {
            if self.eat("[") {
                self.need("]")?;
                Ok(Array)
            } else {
                Ok(Int)
            }
        } else if self.eat("boolean") {
            Ok(Bool)
        } else if self.eat("number") {
            Ok(Num)
        } else {
            Err(self.err("验证类型支持 int、number、boolean 或 int[]"))
        }
    }
    fn header(&mut self, proof: bool, ctor: bool) -> R<Contract> {
        let mut c = Contract::default();
        self.need("(")?;
        if !self.eat(")") {
            loop {
                let key = self.name()?;
                self.need(":")?;
                let k = self.kind()?;
                let optional = self.eat("|");
                if optional {
                    self.need("nil")?;
                }
                if key == "result" || c.params.iter().any(|(n, _, _)| *n == key) {
                    return Err(self.err("参数名重复或占用 result"));
                }
                c.params.push((key, k, optional));
                if self.eat(")") {
                    break;
                }
                self.need(",")?;
            }
        }
        if proof {
            c.ret = Some(Bool);
        } else if !ctor {
            self.need(":")?;
            if !self.eat("void") {
                c.ret = Some(self.kind()?);
            }
        }
        while self.eat("requires") {
            c.pre.push(self.clause()?);
        }
        while self.eat("ensures") {
            c.post.push(self.clause()?);
        }
        c.body = self.group("{", "}")?;
        Ok(c)
    }
    fn block(&mut self, mut paths: Vec<State>, (start, end): Span) -> R<Vec<State>> {
        self.depth += 1;
        if self.depth > 48 {
            return Err(self.err("验证块嵌套过深"));
        }
        let mut pc = start;
        while pc < end {
            let mut next = vec![];
            let mut after = None;
            for mut st in paths {
                if st.done {
                    next.push(st);
                    continue;
                }
                self.i = pc;
                if self.eat("if") {
                    let test = self.group("(", ")")?;
                    let yes = self.group("{", "}")?;
                    let no = if self.eat("else") {
                        Some(self.group("{", "}")?)
                    } else {
                        None
                    };
                    after = Some(self.i);
                    let value = self.span(&mut st, test)?;
                    let cond = self.condition(&st, &value, pc)?;
                    let mut left = st.clone();
                    left.path.push(cond.clone());
                    st.path.push(format!("(not {cond})"));
                    next.extend(self.block(vec![left], yes)?);
                    if let Some(body) = no {
                        next.extend(self.block(vec![st], body)?);
                    } else {
                        next.push(st);
                    }
                    continue;
                }
                if self.eat("while") {
                    let test = self.group("(", ")")?;
                    let mut inv = vec![];
                    while self.eat("invariant") {
                        inv.push(self.clause()?);
                    }
                    if inv.is_empty() {
                        return Err(self.err("验证循环需要 invariant"));
                    }
                    self.need("decreases")?;
                    let measure = self.clause()?;
                    let body = self.group("{", "}")?;
                    after = Some(self.i);
                    let exit = self.induction(st, test, &inv, measure, body)?;
                    next.push(exit);
                    continue;
                }
                if self.token(pc + 1) == "." && self.peek() != "this" && self.token(pc + 3) == "(" {
                    if self.spec || self.calls > 0 {
                        return Err(self.err("证明表达式与内联函数不允许产生引擎副作用"));
                    }
                    let name = format!("{}.{}", self.peek(), self.token(pc + 2));
                    let rule = SAFETY
                        .get(name.as_str())
                        .ok_or_else(|| self.err("此接口没有已登记的安全契约"))?;
                    let index = rule.arg.ok_or_else(|| self.err("需要带参数的契约"))?;
                    self.i += 3;
                    let (from, to) = self.group("(", ")")?;
                    let mut offset = from;
                    for arg in 0..=index {
                        if arg == index {
                            self.i = offset;
                            let item = self.expression(&mut st, 1)?;
                            self.defined(&st, &item, offset)?;
                            if item.k != Int || !matches!(self.peek(), "," | ")") {
                                return Err(self.err("受约束的参数需要 int 表达式"));
                            }
                            self.check(
                                &st,
                                offset,
                                &format!(
                                    "(and (<= {} {}) (<= {} {}))",
                                    rule.low, item.s, item.s, rule.high
                                ),
                                "E319",
                                &format!("{name} 参数须在 {} 到 {} 之间", rule.low, rule.high),
                            )?;
                        } else {
                            if self.token(offset + 1) != "," {
                                return Err(self.err("请将回调先提取为具名函数"));
                            }
                            offset += 2;
                        }
                    }
                    if self.i > to {
                        return Err(self.err("接口参数不完整"));
                    }
                    if self.p.t[self.i..to]
                        .iter()
                        .any(|t| matches!(t.0, "(" | "[" | "/" | "%" | "+" | "-" | "*"))
                    {
                        return Err(self.err("请将其他接口实参拆为独立语句"));
                    }
                    self.i = to + 1;
                    self.need(";")?;
                    after = Some(self.i);
                    next.push(st);
                    continue;
                }
                if self.eat("return") {
                    if self.peek() != ";" {
                        let v = self.expression(&mut st, 1)?;
                        st.env.insert("result".into(), v);
                    }
                    st.done = true;
                } else if self.eat("assert") {
                    self.need("(")?;
                    let v = self.expression(&mut st, 1)?;
                    self.need(")")?;
                    let cond = self.condition(&st, &v, pc)?;
                    self.check(&st, pc, &cond, "E314", "断言存在反例")?;
                    st.path.push(cond);
                } else {
                    let decl = self.eat("let") || self.eat("const");
                    let name = self.name()?;
                    if name == "result" {
                        return Err(self.err("result 保留给后置条件"));
                    }
                    if !decl && self.eat("[") {
                        let array = st
                            .env
                            .get(&name)
                            .cloned()
                            .ok_or_else(|| self.err("未知数组"))?;
                        self.defined(&st, &array, pc)?;
                        if array.k != Array || st.env.values().filter(|v| v.k == Array).count() != 1
                        {
                            return Err(self.err("验证数组写入需要唯一数组，避免别名"));
                        }
                        let len = st
                            .env
                            .get(&format!("{}.length", array.s))
                            .cloned()
                            .ok_or_else(|| self.err("未知数组长度"))?;
                        let index = self.expression(&mut st, 1)?;
                        let index = self.coerce(&st, index, Int, pc)?;
                        self.need("]")?;
                        self.need("=")?;
                        self.check(
                            &st,
                            pc,
                            &format!("(and (<= 0 {0}) (< {0} {1}))", index.s, len.s),
                            "E316",
                            "验证写入须在已有数组范围内",
                        )?;
                        let value = self.expression(&mut st, 1)?;
                        let v = self.coerce(&st, value, Int, pc)?;
                        let updated = format!("(store {} {} {})", array.s, index.s, v.s);
                        st.env.insert(format!("{updated}.length"), len);
                        st.env.insert(name, Term::new(Array, updated));
                        self.need(";")?;
                        after = Some(self.i);
                        next.push(st);
                        continue;
                    }
                    let kind = if decl {
                        if st.env.contains_key(&name) {
                            return Err(self.err("验证范围内禁止遮蔽变量"));
                        }
                        if self.eat(":") {
                            Some(self.kind()?)
                        } else {
                            None
                        }
                    } else {
                        st.env.get(&name).map(|v| v.k)
                    };
                    let op = self.peek();
                    if !matches!(op, "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "++" | "--") {
                        return Err(self.err("尚未建模此语句，不能证明"));
                    }
                    self.i += 1;
                    let mut v = if matches!(op, "++" | "--") {
                        Term::new(Int, "1")
                    } else {
                        self.expression(&mut st, 1)?
                    };
                    if op != "=" {
                        let old = st
                            .env
                            .get(&name)
                            .cloned()
                            .ok_or_else(|| self.err("变量尚未初始化"))?;
                        v = self.binary(&st, pc, &op[..1], old, v)?;
                    }
                    if !decl && kind.is_none() && !name.starts_with("this.") {
                        return Err(self.err("不允许修改未建模的全局变量"));
                    }
                    if let Some(k) = kind {
                        v = self.coerce(&st, v, k, pc)?;
                    }
                    st.env.insert(name, v);
                }
                self.need(";")?;
                after = Some(self.i);
                next.push(st);
            }
            if next.len() > 128 {
                return Err(self.err("分支超过 128 条路径，请拆分函数"));
            }
            paths = next;
            pc = after.ok_or_else(|| self.err("存在不可达语句"))?;
        }
        self.depth -= 1;
        Ok(paths)
    }
    fn induction(
        &mut self,
        mut st: State,
        test: Span,
        inv: &[Span],
        measure: Span,
        body: Span,
    ) -> R<State> {
        self.predicates(&mut st, inv, false, "E321", "循环入口不满足 invariant")?;
        // Havoc every potentially assigned scalar. Facts on the old SSA symbols remain
        // attached to the entry state and cannot constrain the fresh loop head.
        for i in body.0..body.1 {
            if !matches!(
                self.token(i),
                "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "++" | "--"
            ) {
                continue;
            }
            if self.token(i - 1) == "]" {
                return Err(self.err("归纳循环尚不支持数组写入"));
            }
            let key = if i >= 3 && self.token(i - 2) == "." {
                format!("this.{}", self.token(i - 1))
            } else {
                self.token(i - 1).into()
            };
            if let Some(old) = st.env.get(&key).cloned() {
                if old.k == Array || old.present.is_some() {
                    return Err(self.err("循环更新仅支持非空标量"));
                }
                let value = self.fresh(&mut st, &format!("loop.{key}"), old.k, false);
                st.env.insert(key, value);
            }
        }
        self.predicates(&mut st, inv, true, "", "")?;
        let test_value = self.span(&mut st, test)?;
        let condition = self.condition(&st, &test_value, test.0)?;
        let mut exit = st.clone();
        exit.path.push(format!("(not {condition})"));
        st.path.push(condition);
        let before = self.span(&mut st, measure)?;
        if before.k != Int {
            return Err(self.err("decreases 必须使用整数度量"));
        }
        self.defined(&st, &before, measure.0)?;
        self.check(
            &st,
            measure.0,
            &format!("(>= {} 0)", before.s),
            "E323",
            "循环度量可能为负",
        )?;
        for mut step in self.block(vec![st], body)? {
            if step.done {
                return Err(self.err("归纳循环中暂不支持提前返回"));
            }
            self.predicates(
                &mut step,
                inv,
                false,
                "E322",
                "循环执行后不能保持 invariant",
            )?;
            let after = self.span(&mut step, measure)?;
            self.defined(&step, &after, measure.0)?;
            self.check(
                &step,
                measure.0,
                &format!("(< {} {})", after.s, before.s),
                "E323",
                "decreases 未严格递减",
            )?;
        }
        Ok(exit)
    }

    fn verify(
        &mut self,
        c: &Contract,
        proof: bool,
        fields: &[(String, Kind)],
        inv: &[Span],
        ctor: bool,
    ) -> R<()> {
        self.spec = proof;
        let mut st = State::default();
        for (n, k, optional) in &c.params {
            let value = self.fresh(&mut st, n, *k, *optional);
            st.env.insert(n.clone(), value);
        }
        if !ctor {
            for (n, k) in fields {
                let value = self.fresh(&mut st, n, *k, false);
                st.env.insert(n.clone(), value);
            }
            self.predicates(&mut st, inv, true, "", "")?;
        }
        self.predicates(&mut st, &c.pre, true, "", "")?;
        if !c.pre.is_empty() || !inv.is_empty() && !ctor {
            self.check(
                &st,
                c.body.0,
                "false",
                "E311",
                "入口条件不可满足，拒绝空洞证明",
            )?;
        }
        let entry = st.env.clone();
        for mut path in self.block(vec![st], c.body)? {
            if let Some(k) = c.ret {
                let value = path
                    .env
                    .get("result")
                    .cloned()
                    .ok_or_else(|| self.err("存在未返回结果的路径"))?;
                let v = self.coerce(&path, value, k, c.body.0)?;
                if proof {
                    self.check(&path, c.body.0, &v.s, "E303", "数值命题存在反例")?;
                }
                path.env.insert("result".into(), v);
            }
            for (n, k) in fields {
                let v = path
                    .env
                    .get(n)
                    .cloned()
                    .ok_or_else(|| self.err("构造器没有初始化全部字段"))?;
                self.coerce(&path, v, *k, c.body.0)?;
            }
            for (key, v) in &entry {
                path.env.insert(format!("#old:{key}"), v.clone());
            }
            self.predicates(&mut path, &c.post, false, "E314", "返回路径不满足 ensures")?;
            self.predicates(&mut path, inv, false, "E320", "类操作不能保持 invariant")?;
        }
        Ok(())
    }
}
#[derive(Default)]
struct Plan<'a> {
    erase: Vec<Span>,
    insert: HashMap<usize, Vec<(&'a str, usize)>>,
    guards: HashMap<usize, String>,
    proofs: Vec<Value>,
    functions: HashMap<String, Contract>,
    verified: Vec<Span>,
    reads: std::collections::HashSet<usize>,
}
fn guard(name: &str, k: Kind, optional: bool) -> String {
    let v = format!("p_{name}");
    let pred = |v: &str| match k {
        Bool => format!("type({v}) == \"boolean\""),
        Num => format!("type({v}) == \"number\" and {v} - {v} == 0"),
        _ => format!(
            "type({v}) == \"number\" and {v} >= -9007199254740991 and {v} <= 9007199254740991 and floor({v}) == {v}"
        ),
    };
    let check = if k == Array {
        format!(
            "assert(type({v}) == \"table\" and getn({v}) >= 0 and getn({v}) <= 2147483647 and floor(getn({v})) == getn({v}))\nfor proof_i=1,getn({v}) do assert({}) end\n",
            pred(&format!("{v}[proof_i]"))
        )
    } else {
        format!("assert({})\n", pred(&v))
    };
    if optional {
        format!("if {v} ~= nil then\n{check}end\n")
    } else {
        check
    }
}
impl<'a> Plan<'a> {
    fn run(
        &mut self,
        p: &Parser<'a>,
        start: usize,
        proof: bool,
        fields: &[(String, Kind)],
        inv: &[Span],
        owner: Option<&str>,
    ) -> R<usize> {
        let ctor = p.t[start].0 == "constructor";
        let name = p.t[start].0;
        let mut checker = Check::new(p, start + 1, &self.functions);
        let c = checker.header(proof, ctor)?;
        checker.verify(&c, proof, fields, inv, ctor)?;
        let end = c.body.1 + 1;
        let id = owner.map_or_else(|| name.to_string(), |class| format!("{class}.{name}"));
        self.proofs.push(
            json!({"name":id,"requiresCount":c.pre.len(),"ensuresCount":c.post.len(),"invariantCount":inv.len(),"contractOffset":if !proof && (!c.post.is_empty() || !c.pre.is_empty() || !inv.is_empty()) {Some(p.t[start].1)} else {None},"status":"proved","obligations":checker.solver.count,"engine":"z3","assumptions":checker.assumptions}),
        );
        self.reads.extend(checker.reads);
        self.verified.push((start, end));
        if proof {
            self.erase.push((start - 1, end));
        } else {
            let before = c.body.0;
            self.guards.insert(
                p.t[before - 1].1,
                c.params.iter().map(|(n, k, o)| guard(n, *k, *o)).collect(),
            );
            for &(a, b) in &c.pre {
                let pos = p.t[a].1;
                let tokens = self.insert.entry(before).or_default();
                tokens.extend([("assert", pos), ("(", pos)]);
                tokens.extend_from_slice(&p.t[a..b]);
                tokens.extend([(")", p.t[b].1), (";", p.t[b].1)]);
            }
            for &(a, b) in c.pre.iter().chain(&c.post) {
                self.erase.push((a - 1, b + 1));
            }
            self.loops(p, c.body)?;
            if owner.is_none() {
                self.functions.insert(name.into(), c);
            }
        }
        Ok(end)
    }
    fn loops(&mut self, p: &Parser<'a>, body: Span) -> R<()> {
        let mut checker = Check::new(p, body.0, &self.functions);
        while checker.i < body.1 {
            if matches!(checker.peek(), "invariant" | "decreases") {
                let start = checker.i;
                checker.i += 1;
                checker.clause()?;
                self.erase.push((start, checker.i));
            } else {
                checker.i += 1;
            }
        }
        Ok(())
    }
    fn class(&mut self, p: &Parser<'a>, start: usize, end: usize) -> R<()> {
        let mut fields = vec![];
        let mut inv = vec![];
        let mut methods = vec![];
        let mut v = Check::new(p, start + 2, &self.functions);
        if v.eat("implements") {
            loop {
                v.name()?;
                if !v.eat(",") {
                    break;
                }
            }
        }
        v.need("{")?;
        while v.i < end {
            if v.eat("invariant") {
                let span = v.clause()?;
                self.erase.push((span.0 - 1, span.1 + 1));
                inv.push(span);
                continue;
            }
            let private = v.eat("private");
            if !private {
                v.eat("public");
            }
            let readonly = v.eat("readonly");
            let at = v.i;
            let n = v.name()?;
            if v.eat(":") {
                if !private && !readonly {
                    return Err(v.err("不变量字段需要 private 或 readonly，避免外部写入"));
                }
                let k = v.kind()?;
                if k == Array {
                    return Err(v.err("不变量字段仅支持标量"));
                }
                v.need(";")?;
                fields.push((format!("this.{n}"), k));
            } else {
                methods.push(at);
                v.header(false, n == "constructor")?;
            }
        }
        if !methods.iter().any(|&i| p.t[i].0 == "constructor") {
            return Err(v.err("不变量类需要显式构造器"));
        }
        self.verified.push((start, end));
        for at in methods {
            self.run(p, at, false, &fields, &inv, Some(p.t[start + 1].0))?;
        }
        Ok(())
    }
}
impl<'p, 'a> Check<'p, 'a> {
    fn new(p: &'p Parser<'a>, i: usize, functions: &'p HashMap<String, Contract>) -> Self {
        Self {
            p,
            i,
            solver: Solver::default(),
            functions,
            calls: 0,
            assumptions: Default::default(),
            spec: false,
            depth: 0,
            reads: Default::default(),
        }
    }
}
pub(super) fn prepare(p: &mut Parser) -> R<()> {
    let mut plan = Plan::default();
    let mut i = 0;
    let mut prefix = 0;
    while i + 1 < p.t.len() {
        let mut v = Check::new(p, i, &plan.functions);
        if v.peek() == "declare" && v.token(i + 1) == "function" {
            v.clause()?;
            i = v.i;
            prefix = i;
            continue;
        }
        if matches!(
            v.peek(),
            "class" | "function" | "prove" | "model" | "frame" | "while"
        ) && v.token(i + 1) != "."
        {
            let keyword = v.peek();
            v.i += 1;
            while !matches!(v.peek(), "{" | "") {
                v.i += 1;
            }
            if v.peek() == "" {
                break;
            }
            let open = v.i;
            let body = v.group("{", "}")?;
            let end = body.1 + 1;
            if keyword == "model" && v.token(i + 2) == "implements" {
                let at = i + 3;
                let step = v.token(at);
                if !plan.functions.get(step).is_some_and(|c| {
                    matches!(c.params.as_slice(), [(_, Int, false)]) && c.ret == Some(Int)
                }) {
                    return Err(p.at(at, "E333", "请先声明纯转移函数 step(state: int): int"));
                }
                let mut model = parser(p.src, HashMap::new());
                model.t.clone_from(&p.t);
                model.i = i + 1;
                let edges = model.model(true)?;
                let mut check = Check::new(p, at, &plan.functions);
                check.spec = true;
                let mut st = State::default();
                let input = check.fresh(&mut st, "state", Int, false);
                st.path.push(format!(
                    "(and (<= 0 {0}) (< {0} {1}))",
                    input.s,
                    edges.len()
                ));
                let output = check.invoke(&st, at, step, vec![input.clone()])?;
                if output.k != Int {
                    return Err(p.at(at, "E333", "转移函数必须返回 int"));
                }
                let mut allowed = String::from("(or");
                for (from, row) in edges.iter().enumerate() {
                    for to in row {
                        allowed.push_str(&format!(
                            " (and (= {} {from}) (= {} {to}))",
                            input.s, output.s
                        ));
                    }
                }
                allowed.push(')');
                check.check(
                    &st,
                    at,
                    &allowed,
                    "E333",
                    "实现可能产生模型未允许的状态转移",
                )?;
                plan.proofs.push(json!({"transitionOffset":p.t[at].1,"model":p.t[i+1].0,"implementation":step,"status":"proved","engine":"z3","obligations":check.solver.count}));
            }
            let annotated = p.t[i..open].iter().any(|t| {
                matches!(
                    t.0,
                    "requires" | "ensures" | "int" | "invariant" | "decreases"
                )
            });
            let inner = p.t[body.0..body.1]
                .iter()
                .any(|t| matches!(t.0, "invariant" | "decreases" | "ensures" | "requires"));
            if keyword == "function" && !annotated && !inner && v.token(body.0) == "return" {
                v.i = i + 2;
                if let Ok(helper) = v.header(false, false)
                    && helper.body == body
                    && helper.ret.is_some()
                {
                    plan.functions.insert(p.t[i + 1].0.into(), helper);
                }
            }
            if keyword == "class" && (inner || p.t[body.0..body.1].iter().any(|t| t.0 == "int")) {
                plan.class(p, i, body.1)?;
            } else if matches!(keyword, "function" | "prove")
                && (annotated
                    || inner
                    || keyword == "prove" && p.t[i..open].iter().any(|t| t.0 == "number"))
            {
                plan.run(p, i + 1, keyword == "prove", &[], &[], None)?;
            } else if keyword == "while" && annotated {
                let mut checker = Check::new(p, prefix, &plan.functions);
                checker.block(vec![State::default()], (prefix, end))?;
                plan.proofs.push(json!({"name":"while","status":"proved","engine":"z3","obligations":checker.solver.count}));
                plan.reads.extend(checker.reads);
                plan.loops(p, (i, end))?;
                plan.verified.push((prefix, end));
            }
            i = end;
            prefix = end;
        } else if v.peek() == "{" {
            i = v.group("{", "}")?.1 + 1;
        } else {
            i += 1;
        }
    }
    // Check closed calls even in otherwise unannotated code. Dynamic inputs
    // retain entry guards, and calls within verified bodies are handled symbolically.
    for (at, &(name, _)) in p.t.iter().enumerate() {
        let Some(c) = plan.functions.get(name) else {
            continue;
        };
        if c.pre.is_empty() && !c.params.iter().any(|(_, k, _)| matches!(k, Int | Array)) {
            continue;
        }
        if p.t.get(at + 1).is_none_or(|t| t.0 != "(")
            || at > 0 && matches!(p.t[at - 1].0, "function" | "." | "?.")
            || plan.verified.iter().any(|&(a, b)| a <= at && at < b)
        {
            continue;
        }
        let mut chk = Check::new(p, at + 1, &plan.functions);
        let (begin, end) = chk.group("(", ")")?;
        if p.t[begin..end].iter().any(|t| {
            !matches!(
                t.0,
                "[" | "]"
                    | "!"
                    | "&&"
                    | "||"
                    | "=="
                    | "!="
                    | "==="
                    | "!=="
                    | "<"
                    | "<="
                    | ">"
                    | ">="
                    | "true"
                    | "false"
                    | "nil"
                    | "+"
                    | "-"
                    | "*"
                    | "/"
                    | "%"
                    | ","
                    | "("
                    | ")"
            ) && !t.0.starts_with(|c: char| c.is_ascii_digit())
        }) {
            let mut row = p.at(at, "", "");
            row["call"] = json!(name);
            row["requiresCount"] = json!(c.pre.len());
            p.out.runtime_checks.push(row);
            continue;
        }
        let mut state = State::default();
        chk.i = begin;
        for (key, k, optional) in &c.params {
            if chk.i >= end {
                return Err(p.at(at, "E211", "调用参数不足"));
            }
            let value = chk.expression(&mut state, 1)?;
            let value = if *optional && value.k == Nil {
                value
            } else {
                chk.coerce(&state, value, *k, at)?
            };
            state.env.insert(key.clone(), value);
            if !chk.eat(",") {
                break;
            }
        }
        if c.params
            .iter()
            .any(|(key, _, _)| !state.env.contains_key(key))
        {
            return Err(p.at(at, "E211", "调用参数不足"));
        }
        for &pre in &c.pre {
            let term = chk.span(&mut state, pre)?;
            let cond = chk.condition(&state, &term, pre.0)?;
            chk.check(
                &state,
                at,
                &cond,
                "E313",
                &format!("调用 {name} 不满足 requires"),
            )?;
        }
        if chk.solver.count > 0 {
            plan.proofs.push(
                json!({"call":name,"engine":"z3","obligations":chk.solver.count,"status":"proved"}),
            );
        }
    }
    if plan.verified.is_empty() {
        return Ok(());
    }
    let mut skip = vec![false; p.t.len()];
    for (a, b) in plan.erase {
        skip[a..b].fill(true);
    }
    let mut tokens = vec![];
    for (i, &(word, at)) in p.t.iter().enumerate() {
        if let Some(insert) = plan.insert.remove(&i) {
            tokens.extend(insert);
        }
        if !skip[i] {
            let word = if word == "int"
                && i > 0
                && p.t[i - 1].0 == ":"
                && plan.verified.iter().any(|&(a, b)| a <= i && i < b)
            {
                "number"
            } else {
                word
            };
            tokens.push((word, at));
        }
    }
    p.t = tokens;
    p.guards = plan.guards;
    p.proven_reads = plan.reads;
    p.out.checks.extend(plan.proofs);
    Ok(())
}

// Compare specifications on arbitrary inputs and outputs, never just the current body.
pub(super) fn refinement(old: &str, new: &str) -> R<()> {
    let src = format!("{old} {{}} {new} {{}}");
    let p = parser(&src, HashMap::new());
    let functions = HashMap::new();
    let mut v = Check::new(&p, 0, &functions);
    let mut read = || -> R<Contract> {
        v.need("function")?;
        v.name()?;
        let c = v.header(false, false)?;
        if c.body.0 != c.body.1 {
            return Err(json!({"reason":"invalid header"}));
        }
        Ok(c)
    };
    let a = read()?;
    let b = read()?;
    if !v.peek().is_empty()
        || a.params != b.params
        || a.ret != b.ret
        || a.params.iter().any(|(_, k, o)| *o || *k == Array)
        || a.ret == Some(Array)
    {
        return Err(json!({"reason":"signature or unsupported types"}));
    }
    let mut st = State::default();
    for (n, k, _) in &a.params {
        let val = v.fresh(&mut st, n, *k, false);
        st.env.insert(n.clone(), val);
    }
    v.predicates(&mut st, &a.pre, true, "", "")?;
    v.predicates(
        &mut st,
        &b.pre,
        false,
        "E345",
        "新前置条件排除了原先允许的输入",
    )?;
    if let Some(k) = a.ret {
        let val = v.fresh(&mut st, "result", k, false);
        st.env.insert("result".into(), val);
    }
    v.predicates(&mut st, &b.post, true, "", "")?;
    v.predicates(
        &mut st,
        &a.post,
        false,
        "E346",
        "新后置条件允许原先禁止的结果",
    )
}
