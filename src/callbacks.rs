use super::*;

impl Parser<'_> {
    // Called after '('. Look past an untyped parameter list before treating it as a group.
    pub(super) fn starts_arrow(&self) -> bool {
        if self.peek() == ")" || self.t.get(self.i + 1).is_some_and(|t| t.0 == ":") {
            return true;
        }
        let mut i = self.i + 1;
        while self.t.get(i).is_some_and(|t| t.0 == ",") {
            i += 2;
        }
        matches!(self.t.get(i..i + 3), Some([(")", _), ("=", _), (">", _)]))
    }

    pub(super) fn arrow(&mut self, start: usize) -> R<Expr> {
        if self.pure {
            return Err(self.at(start, "E301", "纯函数和证明中不能创建回调"));
        }
        if self.in_arrow {
            return Err(self.at(start, "E245", "暂不支持嵌套箭头函数，请改用具名函数"));
        }
        let expected = self.expected.remove(&start);
        let bare = self.t[start].0 != "(";
        let saved = self.vars.clone();
        // Lua 4 upvalues are read-only snapshots. Globals remain live lookups.
        for (key, v) in &mut self.vars {
            if !key.contains('.') && !v.code.starts_with("cts_") {
                v.code.insert(0, '%');
            }
        }
        let mut params = Vec::new();
        let mut types = Vec::new();
        if !self.eat(")") {
            loop {
                let key = self.id()?;
                if self.vars.contains_key(key) || self.funcs.contains_key(key) {
                    return Err(self.err("E204", "箭头函数参数名重复或遮蔽外层名称"));
                }
                let ty = if !bare && self.eat(":") {
                    self.ty()?
                } else {
                    expected
                        .as_ref()
                        .and_then(|s| s.args.get(types.len()))
                        .cloned()
                        .ok_or_else(|| self.err("E217", "不能推断回调参数，请补充参数类型"))?
                };
                let code = format!("cb_{key}");
                params.push(code.clone());
                types.push(ty.clone());
                self.vars.insert(key.into(), Expr { code, ty });
                if bare || self.eat(")") {
                    break;
                }
                self.need(",")?;
            }
        }
        let declared = if self.eat(":") {
            Some(if self.eat("void") {
                "void".into()
            } else {
                self.ty()?
            })
        } else {
            None
        };
        self.need("=")?;
        self.need(">")?;
        let outer_switches = std::mem::take(&mut self.switches);
        let outer_loops = std::mem::take(&mut self.loops);
        let outer_return = self.returns.take();
        let was_returned = self.returned;
        self.in_arrow = true;
        let (body, ret) = if self.peek() == "{" {
            self.returns = Some(declared.unwrap_or_else(|| "#infer".into()));
            let body = self.block()?;
            let mut ret = self.returns.take().unwrap();
            if ret == "#infer" {
                ret = "void".into();
            }
            if ret != "void" && !self.returned {
                return Err(self.at(start, "E215", "箭头函数存在未返回的路径"));
            }
            (body, ret)
        } else {
            let value = self.expr(1)?;
            if let Some(t) = &declared {
                self.check(start, &value, t)?;
            }
            (
                format!("return {}\n", value.code),
                declared.unwrap_or(value.ty),
            )
        };
        self.in_arrow = false;
        self.vars = saved;
        self.loops = outer_loops;
        self.switches = outer_switches;
        self.returns = outer_return;
        self.returned = was_returned;
        let code = format!("function({})\n{body}end", params.join(", "));
        let sig = Sig {
            args: types,
            ret: if ret == "void" { "unknown".into() } else { ret },
            pure: false,
            user: false,
        };
        self.arrow_signatures.insert(start, sig.clone());
        Ok(Expr {
            code,
            ty: self.signature(sig),
        })
    }
    pub(super) fn hint_callback(&mut self, ty: &str) {
        if let Some(sig) = self.funcs.get(ty).filter(|_| ty.starts_with("#fn")) {
            self.expected.insert(self.i, sig.clone());
        }
    }
    pub(super) fn describe(&self, ty: &str) -> String {
        if let Some(sig) = self.funcs.get(ty).filter(|_| ty.starts_with("#fn")) {
            let ret = if sig.ret == "unknown" {
                "void"
            } else {
                &sig.ret
            };
            return format!("({}) => {ret}", sig.args.join(", "));
        }
        ty.into()
    }
    pub(super) fn signature(&mut self, mut sig: Sig) -> String {
        sig.user = false;
        sig.pure = false;
        if let Some((key, _)) = self
            .funcs
            .iter()
            .find(|(k, v)| k.starts_with("#fn") && v.args == sig.args && v.ret == sig.ret)
        {
            return key.clone();
        }
        let key = format!("#fn{}", self.funcs.len());
        self.funcs.insert(key.clone(), sig);
        key
    }
    pub(super) fn function_type(&mut self) -> R<String> {
        let mut args = vec![];
        if !self.eat(")") {
            loop {
                self.id()?;
                self.need(":")?;
                args.push(self.ty()?);
                if self.eat(")") {
                    break;
                }
                self.need(",")?;
            }
        }
        self.need("=")?;
        self.need(">")?;
        let ret = if self.eat("void") {
            "unknown".into()
        } else {
            self.ty()?
        };
        Ok(self.signature(Sig {
            args,
            ret,
            pure: false,
            user: false,
        }))
    }
}
