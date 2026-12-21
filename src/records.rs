use super::*;
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Records {
    pub(super) shapes: HashMap<String, BTreeMap<String, String>>,
    pub(super) aliases: HashMap<String, String>,
    pub(super) readonly: std::collections::HashSet<String>,
}
impl Parser<'_> {
    pub(super) fn record_decl(&mut self, alias: bool) -> R<()> {
        let pos = self.i;
        let name = self.id()?;
        if self.record_type(name).is_some() || self.known_class(name) {
            return Err(self.at(pos, "E204", "类型已存在"));
        }
        let old_scope = self.begin_type(name)?;
        if alias {
            self.need("=")?;
            if self.peek() != "{" {
                let ty = self.ty()?;
                self.need(";")?;
                self.generic.scope = old_scope;
                self.records.aliases.insert(name.into(), ty);
                return Ok(());
            }
        }
        self.need("{")?;
        let mut fields = BTreeMap::new();
        while !self.eat("}") {
            let readonly = self.eat("readonly");
            let key = self.id()?;
            if self.eat("(") {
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
                self.need(":")?;
                let ret = if self.eat("void") {
                    "unknown".into()
                } else {
                    self.result_type()?
                };
                self.need(";")?;
                let method = format!("{name}:{key}");
                if self
                    .funcs
                    .insert(
                        method,
                        Sig {
                            args,
                            ret,
                            pure: false,
                            user: false,
                        },
                    )
                    .is_some()
                {
                    return Err(self.err("E204", "接口方法重复"));
                }
                continue;
            }
            let optional = self.eat("?");
            self.need(":")?;
            let mut ty = self.ty()?;
            if optional {
                ty.push_str("|nil")
            }
            if fields.insert(key.into(), ty).is_some() {
                return Err(self.err("E204", "字段重复"));
            }
            if readonly {
                self.records.readonly.insert(format!("{name}.{key}"));
            }
            if !self.eat(",") && !self.eat(";") && self.peek() != "}" {
                return Err(self.err("E101", "字段需要逗号或分号分隔"));
            }
        }
        self.eat(";");
        self.generic.scope = old_scope;
        self.records.shapes.insert(name.into(), fields);
        Ok(())
    }
    pub(super) fn record_type(&self, name: &str) -> Option<String> {
        if self.records.shapes.contains_key(name) {
            Some(name.into())
        } else {
            self.records.aliases.get(name).cloned()
        }
    }
    pub(super) fn literal(&mut self) -> R<Expr> {
        let mut fields = BTreeMap::new();
        let mut parts = vec![];
        while !self.eat("}") {
            let key = self.id()?;
            self.need(":")?;
            let e = self.expr(1)?;
            if fields.insert(key.to_string(), e.ty).is_some() {
                return Err(self.err("E204", "对象字段重复"));
            }
            parts.push(format!("{key} = {}", e.code));
            if self.eat("}") {
                break;
            }
            self.need(",")?;
        }
        let ty = format!("#object{}", self.records.shapes.len());
        self.records.shapes.insert(ty.clone(), fields);
        Ok(Expr {
            ty,
            code: format!("{{{}}}", parts.join(", ")),
        })
    }
    pub(super) fn record_matches(&self, actual: &str, want: &str) -> bool {
        let Some(shape) = self.records.shapes.get(actual) else {
            return false;
        };
        if want.starts_with("Record<") && want.ends_with('>') {
            return shape.is_empty() && actual.starts_with("#object");
        }
        if want == "table" {
            return true;
        }
        let Some(expected) = self.records.shapes.get(want) else {
            return false;
        };
        if self
            .funcs
            .keys()
            .any(|k| k.starts_with(&format!("{want}:")))
        {
            return false;
        }
        shape.keys().all(|k| expected.contains_key(k))
            && expected.iter().all(|(k, t)| {
                let ty = shape.get(k).map_or("nil", String::as_str);
                ty.split('|').all(|part| {
                    t.split('|').any(|a| {
                        a == part
                            || a == "any"
                            || (a.starts_with("Record<") && self.record_matches(part, a))
                            || (part == "never[]" && a.ends_with("[]"))
                    })
                })
            })
    }
    pub(super) fn record_field(&self, key: &str) -> Option<String> {
        let (ty, name) = key.split_once('.')?;
        self.records.shapes.get(ty)?.get(name).cloned()
    }
    pub(super) fn record_readonly(&self, key: &str) -> bool {
        self.records.readonly.contains(key)
    }
    pub(super) fn result_type(&mut self) -> R<String> {
        if !self.eat("[") {
            return self.ty();
        }
        let mut types = vec![self.ty()?];
        while self.eat(",") {
            if self.eat(".") {
                self.need(".")?;
                self.need(".")?;
                self.need("any")?;
                self.need("[")?;
                self.need("]")?;
                types.push("any...".into());
                break;
            }
            types.push(self.ty()?)
        }
        self.need("]")?;
        if types.len() < 2 {
            return Err(self.err("E241", "多返回值至少需要两个类型"));
        }
        Ok(types.join(","))
    }
    pub(super) fn return_values(&mut self, ty: &str) -> R<String> {
        if !ty.contains(',') {
            let i = self.i;
            let e = self.expr(1)?;
            self.check(i, &e, ty)?;
            return Ok(e.code);
        }
        if ty == "any,any..." && self.eat("nil") {
            return Ok("nil".into());
        }
        if !self.eat("[") {
            let i = self.i;
            let call = self.reference(true)?;
            if call.ty.split(',').count() != ty.split(',').count() {
                return Err(self.at(i, "E241", "转发的多返回值类型不匹配"));
            }
            for (actual, expected) in call.ty.split(',').zip(ty.split(',')) {
                self.check(
                    i,
                    &Expr {
                        ty: actual.into(),
                        code: String::new(),
                    },
                    expected,
                )?;
            }
            return Ok(call.code);
        }
        let mut values = vec![];
        for t in ty.split(',') {
            if !values.is_empty() {
                self.need(",")?
            }
            if t == "any..." {
                self.need(".")?;
                self.need(".")?;
                self.need(".")?;
                let tail = self.reference(true)?;
                if !tail.ty.ends_with(",any...") {
                    return Err(self.err("E241", "需要可变多返回值调用"));
                }
                values.push(tail.code);
                break;
            }
            let i = self.i;
            let e = self.expr(1)?;
            self.check(i, &e, t)?;
            values.push(e.code);
        }
        self.need("]")?;
        Ok(values.join(", "))
    }
}
