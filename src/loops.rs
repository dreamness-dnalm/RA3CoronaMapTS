use super::*;

impl Parser<'_> {
    // A continue must reach the condition. A break must skip its side effects.
    pub(super) fn post_test_loop(&mut self) -> R<String> {
        self.locals += 1;
        let id = self.locals;
        self.loops.push(id);
        let body = self.block()?;
        self.loops.pop();
        self.returned = false;
        self.need("while")?;
        self.need("(")?;
        let cond = self.expr(1)?;
        self.need(")")?;
        self.need(";")?;
        Ok(format!(
            "while true do\nlocal stop{id} = false\nrepeat\n{body}until true\nif stop{id} or not ({}) then break end\nend\n",
            cond.code
        ))
    }

    // Keep the increment outside the one-iteration repeat so continue runs it.
    pub(super) fn loop_body(&mut self, counting: bool) -> R<String> {
        self.need("(")?;
        let saved = self.vars.clone();
        self.locals += 1;
        let index = self.locals;
        let mut init = String::new();
        if counting && self.eat("const") {
            return self.iterate(index);
        }
        if counting {
            if self.peek() != "let" {
                return Err(self.err("E230", "for 初始化需要 let 声明"));
            }
            self.depth += 1;
            init = self.statement()?;
            self.depth -= 1;
        }
        let cond = self.expr(1)?;
        let mut advance = String::new();
        if counting {
            self.need(";")?;
            let pos = self.i;
            let n = self.name()?;
            advance = self.update(pos, &n)? + "\n";
        }
        self.need(")")?;
        self.loops.push(index);
        let body = self.block()?;
        self.loops.pop();
        self.vars = saved;
        self.returned = false;
        Ok(format!(
            "do\n{init}while {} do\nlocal stop{index} = false\nrepeat\n{body}until true\nif stop{index} then break end\n{advance}end\nend\n",
            cond.code
        ))
    }

    pub(super) fn update(&mut self, pos: usize, name: &str) -> R<String> {
        let v = self.assignment(pos, name)?;
        if v.code.starts_with('%') && !name.contains('.') {
            return Err(self.at(
                pos,
                "E245",
                "Lua 4 捕获的局部变量只读，请使用对象字段保存可变状态",
            ));
        }
        if self.constants.contains(&v.code) {
            return Err(self.at(pos, "E206", "const 不可修改，需要更新时请改用 let"));
        }
        let op = self.peek();
        if !matches!(op, "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "++" | "--") {
            return Err(self.err("E231", "需要赋值或更新操作"));
        }
        self.i += 1;
        let i = self.i;
        let e = if matches!(op, "++" | "--") {
            Expr {
                code: "1".into(),
                ty: "number".into(),
            }
        } else {
            self.expr(1)?
        };
        self.check(i, &e, &v.ty)?;
        if op == "=" {
            self.check_resource(i, &e, &v.ty, "", 0)?;
        }
        let rhs = if op == "=" {
            self.mark_initialized(name);
            e.code
        } else if op == "+=" && v.ty == "string" {
            format!("{} .. {}", v.code, e.code)
        } else {
            self.check(pos, &v, "number")?;
            if op == "%=" {
                format!("mod({}, {})", v.code, e.code)
            } else {
                format!("{} {} {}", v.code, &op[..1], e.code)
            }
        };
        Ok(format!("{} = {rhs}", v.code))
    }
}
