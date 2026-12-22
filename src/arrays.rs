use super::*;
impl Parser<'_> {
    pub(super) fn array(&mut self) -> R<Expr> {
        let mut values = vec![];
        let mut element = None;
        while !self.eat("]") {
            let i = self.i;
            let e = self.expr(1)?;
            if e.ty.split('|').any(|t| t == "nil") {
                return Err(self.at(i, "E240", "数组元素不能为空，避免 Lua 稀疏表"));
            }
            if let Some(ty) = element.as_deref() {
                self.check(i, &e, ty)?
            } else {
                element = Some(e.ty)
            }
            values.push(e.code);
            if self.eat("]") {
                break;
            }
            self.need(",")?;
        }
        Ok(Expr {
            code: format!("{{{}}}", values.join(", ")),
            ty: format!("{}[]", element.as_deref().unwrap_or("never")),
        })
    }

    // Cache the receiver and index before the RHS, including for compound assignments.
    pub(super) fn array_write(&mut self, base: &Expr, element: &str) -> R<String> {
        let at = self.i;
        let index = self.expr(1)?;
        self.check(at, &index, "number")?;
        self.need("]")?;
        let op = self.peek();
        if !matches!(op, "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "++" | "--") {
            return Err(self.err("E231", "需要数组赋值或更新运算符"));
        }
        self.i += 1;
        let pos = self.i;
        let rhs = if matches!(op, "++" | "--") {
            Expr {
                ty: "number".into(),
                code: "1".into(),
            }
        } else {
            self.expr(1)?
        };
        self.check(pos, &rhs, element)?;
        self.check_resource(pos, &rhs, element, "", 0)?;
        if op == "=" {
            return Ok(format!(
                "ra3ts_set({}, {}, {})",
                base.code, index.code, rhs.code
            ));
        }
        let value = if element == "string" && op == "+=" {
            format!("old .. {}", rhs.code)
        } else if element != "number" {
            return Err(self.at(pos, "E203", "数组更新需要数字元素或字符串 +="));
        } else if op == "%=" {
            format!("mod(old,{})", rhs.code)
        } else {
            format!("old {} {}", &op[..1], rhs.code)
        };
        Ok(format!(
            "do local arr = {} local idx = {} local old = arr[idx+1] if old == nil then error(\"E246: missing array element\") end ra3ts_set(arr, idx, {value}) end",
            base.code, index.code
        ))
    }
    pub(super) fn index(&mut self, base: Expr) -> R<Expr> {
        if let Some((key, value)) = base
            .ty
            .strip_prefix("Record<")
            .and_then(|t| t.strip_suffix('>'))
            .and_then(|t| t.split_once(':'))
        {
            let i = self.i;
            let index = self.expr(1)?;
            self.check(i, &index, key)?;
            self.need("]")?;
            return Ok(Expr {
                code: format!("{}[{}]", base.code, index.code),
                ty: format!("{value}|nil"),
            });
        }
        let safe = self.proven_reads.contains(&self.t[self.i - 1].1);
        let ty = base
            .ty
            .strip_suffix("[]")
            .ok_or_else(|| self.err("E240", "索引需要非空数组"))?;
        let i = self.i;
        let e = self.expr(1)?;
        self.check(i, &e, "number")?;
        self.need("]")?;
        Ok(Expr {
            code: format!("{}[({}) + 1]", base.code, e.code),
            ty: if safe { ty.into() } else { format!("{ty}|nil") },
        })
    }

    pub(super) fn iterate(&mut self, id: usize) -> R<String> {
        let name = self.id()?;
        if self.vars.contains_key(name) {
            return Err(self.err("E204", "循环变量重名"));
        }
        let (ty, header) = if self.eat("in") {
            let pos = self.i;
            let table = self.id()?;
            let (key, code) = if let Some(v) = self.vars.get(table) {
                let Some((key, _)) =
                    v.ty.strip_prefix("Record<")
                        .and_then(|t| t.strip_suffix('>'))
                        .and_then(|t| t.split_once(':'))
                else {
                    return Err(self.at(
                        pos,
                        "E242",
                        "for in 需要枚举或 Record，数组请使用 for of",
                    ));
                };
                (key.to_owned(), v.code.clone())
            } else if self.enums.contains_key(table)
                || FIELDS.iter().any(|k| k.starts_with(&format!("{table}.")))
            {
                self.reject_context_table(pos, table)?;
                self.keep_enum(pos, table);
                ("string".to_owned(), table.to_owned())
            } else {
                return Err(self.at(pos, "E242", "for in 需要枚举或 Record，数组请使用 for of"));
            };
            (key, format!("for item{id},value{id} in {code} do\n"))
        } else {
            self.need("of")?;
            let arr = self.expr(1)?;
            let ty = arr
                .ty
                .strip_suffix("[]")
                .filter(|t| !t.contains('|'))
                .ok_or_else(|| self.err("E240", "for of 只遍历非空数组，请先判空或缩小联合类型"))?;
            (
                ty.to_owned(),
                format!(
                    "local list{id} = {}\nfor idx{id}=1,getn(list{id}) do\nlocal item{id}=list{id}[idx{id}]\n",
                    arr.code
                ),
            )
        };
        self.need(")")?;
        let code = format!("item{id}");
        self.constants.insert(code.clone());
        self.vars.insert(name.into(), Expr { code, ty });
        self.loops.push(id);
        let body = self.block()?;
        self.loops.pop();
        self.vars.remove(name);
        self.returned = false;
        Ok(format!(
            "do\n{header}local stop{id}=false\nrepeat\n{body}until true\nif stop{id} then break end\nend\nend\n",
        ))
    }

    pub(super) fn destructure(&mut self, immutable: bool) -> R<String> {
        let mut names = vec![];
        loop {
            let name = self.id()?;
            if self.vars.contains_key(name)
                || self.funcs.contains_key(name)
                || names.contains(&name)
            {
                return Err(self.err("E204", "解构变量重名"));
            }
            names.push(name);
            if self.eat("]") {
                break;
            }
            self.need(",")?;
        }
        self.need("=")?;
        let pos = self.i;
        let call = self.reference(true)?;
        self.need(";")?;
        let types: Vec<_> = call.ty.split(',').collect();
        if types.len() < 2 || types.len() != names.len() {
            return Err(self.at(pos, "E241", "解构变量数量必须匹配已登记的多返回值"));
        }
        let mut lhs = Vec::new();
        for (name, ty) in names.into_iter().zip(types) {
            self.locals += 1;
            let code = if self.depth > 0 {
                format!("v{}_{}", self.locals, name)
            } else {
                format!("cts_{name}")
            };
            if immutable {
                self.constants.insert(code.clone());
            }
            self.vars.insert(
                name.into(),
                Expr {
                    code: code.clone(),
                    ty: ty.into(),
                },
            );
            lhs.push(code);
        }
        Ok(format!(
            "{}{} = {}\n",
            if self.depth > 0 { "local " } else { "" },
            lhs.join(", "),
            call.code
        ))
    }
}
