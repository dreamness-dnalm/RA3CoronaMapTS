use super::*;

// Raw template text must not be tokenized as comments, imports, or names.
pub(super) fn tokens(src: &str) -> Vec<(&str, usize)> {
    let mut result = vec![];
    let mut at = 0;
    let mut literal = false;
    let mut levels: Vec<usize> = vec![];
    while at < src.len() {
        if literal {
            if src[at..].starts_with('`') {
                result.push(("`", at));
                literal = false;
                at += 1;
            } else if src[at..].starts_with("${") {
                result.push(("{", at));
                levels.push(0);
                literal = false;
                at += 2;
            } else {
                if src.as_bytes()[at] == b'\\' {
                    at += 1;
                }
                at += src[at..].chars().next().map_or(0, char::len_utf8);
            }
            continue;
        }
        let m = TOKEN.find_at(src, at).unwrap();
        at = m.end();
        let token = m.as_str();
        if token.trim().is_empty() || token.starts_with("//") || token.starts_with("/*") {
            continue;
        }
        if token == "`" {
            literal = true;
        } else if let Some(level) = levels.last_mut() {
            if token == "{" {
                *level += 1;
            }
            if token == "}" {
                if *level == 0 {
                    levels.pop();
                    literal = true;
                } else {
                    *level -= 1;
                }
            }
        }
        result.push((token, m.start()));
    }
    result
}
impl Parser<'_> {
    pub(super) fn template(&mut self) -> R<Expr> {
        let mut offset = self.t[self.i - 1].1 + 1;
        let mut parts = vec![];
        loop {
            let mut chars = self.src[offset..self.t[self.i].1].chars();
            let mut text = String::new();
            while let Some(ch) = chars.next() {
                text.push(if ch == '\\' {
                    match chars.next() {
                        Some('n') => '\n',
                        Some('t') => '\t',
                        Some('r') => '\r',
                        Some(c @ ('\\' | '`' | '$')) => c,
                        _ => return Err(self.err("E103", "模板转义无效")),
                    }
                } else {
                    ch
                });
            }
            parts.push(quote(&text));
            if self.eat("`") {
                break;
            }
            self.need("{")?;
            parts.push(format!("tostring({})", self.expr(1)?.code));
            self.need("}")?;
            offset = self.t[self.i - 1].1 + 1;
        }
        Ok(Expr {
            code: format!("({})", parts.join(" .. ")),
            ty: "string".into(),
        })
    }

    pub(super) fn switch_stmt(&mut self) -> R<String> {
        self.enter()?;
        self.need("(")?;
        let value = self.expr(1)?;
        self.need(")")?;
        self.need("{")?;
        self.locals += 1;
        let id = self.locals;
        let depth = self.loops.len();
        self.switches.push((id, depth));
        let mut code = format!(
            "do\nlocal key{id} = {}\nlocal match{id} = 0\nlocal next{id}=false\n",
            value.code
        );
        let mut bodies = vec![];
        let mut default = None;
        let mut terminal = false;
        while !self.eat("}") {
            let n = bodies.len() + 1;
            if self.eat("case") {
                let pos = self.i;
                let label = self.expr(1)?;
                self.check(pos, &label, &value.ty)?;
                code.push_str(&format!(
                    "if match{id} == 0 and key{id} == {} then match{id} = {n} end\n",
                    label.code
                ));
            } else {
                self.need("default")?;
                if default.replace(n).is_some() {
                    return Err(self.err("E247", "switch 只能有一个 default"));
                }
            }
            self.need(":")?;
            let scope = self.vars.clone();
            let mut body = String::new();
            self.returned = false;
            while !matches!(self.peek(), "case" | "default" | "}") {
                if self.returned {
                    return Err(self.err("E216", "return 后存在不可达语句"));
                }
                let origin = self.i;
                let stmt = self.statement()?;
                if self.out.tracing {
                    body.push_str(&mapping::mark(origin, &stmt));
                } else {
                    body.push_str(&stmt);
                }
            }
            self.vars = scope;
            terminal = self.returned && (n == 1 || terminal);
            bodies.push(format!(
                "if match{id} > 0 and match{id} <= {n} then\n{body}end\n"
            ));
        }
        self.returned = terminal && default.is_some();
        self.switches.pop();
        if let Some(n) = default {
            code.push_str(&format!("if match{id} == 0 then match{id} = {n} end\n"));
        }
        code.push_str("repeat\n");
        code.push_str(&bodies.concat());
        code.push_str("until true\n");
        if depth > 0 {
            let forward = self
                .switches
                .last()
                .filter(|(_, d)| *d == depth)
                .map(|(outer, _)| format!("next{outer}=true "))
                .unwrap_or_default();
            code.push_str(&format!("if next{id} then {forward}break end\n"));
        }
        self.depth -= 1;
        Ok(code + "end\n")
    }
}
