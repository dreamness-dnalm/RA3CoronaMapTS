use super::*;
use std::collections::{BTreeSet, HashSet};

#[derive(Default)]
pub(super) struct Classes {
    names: HashSet<String>,
    active: Option<String>,
    pub(super) hidden: HashSet<String>,
    pub(super) implements: HashSet<(String, String)>,
    pub(super) fields: HashMap<String, String>,
    pub(super) readonly: HashSet<String>,
    pending: BTreeSet<String>,
    constructor: bool,
}

impl Parser<'_> {
    pub(super) fn known_class(&self, name: &str) -> bool {
        self.classes.names.contains(name)
    }
    pub(super) fn class(&mut self, tag: Option<&str>) -> R<()> {
        let pos = self.i;
        let name = self.id()?;
        if self.vars.contains_key(name)
            || self.funcs.contains_key(name)
            || self
                .funcs
                .keys()
                .any(|k| k.starts_with(&format!("{name}:")))
            || !self.classes.names.insert(name.into())
        {
            return Err(self.at(pos, "E204", "类名重复或与宿主类型冲突"));
        }
        let old_scope = self.begin_type(name)?;
        let mut interfaces = vec![];
        if self.eat("implements") {
            loop {
                interfaces.push(self.ty()?);
                if !self.eat(",") {
                    break;
                }
            }
        }
        self.classes.active = Some(name.into());
        self.need("{")?;
        let tag_value = tag.map_or_else(|| "newtag()".into(), |key| format!("_meta.tags.{key}"));
        self.out.init.push_str(&format!("ra3ts_class_{name} = {{}}\nra3ts_tag_{name} = {tag_value}\nsettagmethod(ra3ts_tag_{name}, \"index\", function(t, k) return ra3ts_class_{name}[k] end)\n"));
        if tag.is_some() {
            self.out
                .init
                .push_str(&format!("{name} = ra3ts_class_{name}\n"));
        }
        let mut built = false;
        while !self.eat("}") {
            let private = self.eat("private");
            if !private {
                self.eat("public");
            }
            let shared = self.eat("static");
            let readonly = self.eat("readonly");
            let key = self.id()?;
            let field = format!("{name}.{key}");
            if private {
                let hidden = if shared || self.peek() == ":" {
                    field.clone()
                } else {
                    format!("{name}:{key}")
                };
                self.classes.hidden.insert(hidden);
            }
            if self.vars.contains_key(&field)
                || self.funcs.contains_key(&field)
                || self.classes.fields.contains_key(&field)
                || self.funcs.contains_key(&format!("{name}:{key}"))
            {
                return Err(self.err("E204", "字段或方法重复"));
            }
            if self.eat(":") {
                if shared {
                    let ty = self.ty()?;
                    self.need("=")?;
                    let at = self.i;
                    let value = self.expr(1)?;
                    self.check(at, &value, &ty)?;
                    self.need(";")?;
                    let code = format!("ra3ts_class_{name}.{key}");
                    self.out
                        .init
                        .push_str(&format!("{code} = {}\n", value.code));
                    if readonly {
                        self.constants.insert(code.clone());
                    }
                    self.vars.insert(field, Expr { code, ty });
                    continue;
                }
                if built {
                    return Err(self.err("E220", "请在构造函数之前声明字段"));
                }
                let ty = self.ty()?;
                self.need(";")?;
                if readonly {
                    self.classes.readonly.insert(field.clone());
                }
                self.classes.pending.insert(field.clone());
                self.classes.fields.insert(field, ty);
                continue;
            }
            if readonly {
                return Err(self.err("E220", "readonly 仅适用于字段"));
            }
            let ctor = key == "constructor";
            if shared {
                if ctor {
                    return Err(self.err("E220", "构造器不能是 static"));
                }
                self.private
                    .insert(field, format!("ra3ts_class_{name}.{key}"));
                self.i -= 1;
                self.procedure(Some(name), None)?;
                continue;
            }
            if ctor == built {
                return Err(self.err("E220", "请先定义且仅定义一个 constructor"));
            }
            self.classes.constructor = ctor;
            self.vars.insert(
                "this".into(),
                Expr {
                    code: "self".into(),
                    ty: name.into(),
                },
            );
            self.constants.insert("self".into());
            self.i -= 1;
            self.procedure(None, Some(name))?;
            self.vars.remove("this");
            self.classes.constructor = false;
            if let Some(missing) = self.classes.pending.first() {
                return Err(self.at(pos, "E221", &format!("构造函数须直接初始化字段 {missing}")));
            }
            built = true;
        }
        if !built {
            if !self.classes.pending.is_empty() {
                return Err(self.at(pos, "E220", "请定义 constructor 初始化实例字段"));
            }
            self.funcs.insert(
                format!("{name}:constructor"),
                Sig {
                    args: vec![],
                    ret: name.into(),
                    pure: false,
                    user: false,
                },
            );
            self.out.init.push_str(&format!("function ra3ts_new_{name}() local self = {{}} settag(self,ra3ts_tag_{name}) return self end\n"));
        }
        for interface in interfaces {
            let fields = self
                .records
                .shapes
                .get(&interface)
                .ok_or_else(|| self.at(pos, "E249", "implements 需要接口名称"))?;
            for (k, t) in fields {
                let key = format!("{name}.{k}");
                if self.classes.hidden.contains(&key)
                    || self.classes.fields.get(&key) != Some(t)
                        && (!t.ends_with("|nil") || self.classes.fields.contains_key(&key))
                    || self.classes.readonly.contains(&key)
                        && !self.record_readonly(&format!("{interface}.{k}"))
                {
                    return Err(self.at(
                        pos,
                        "E249",
                        &format!("缺少公开字段 {k} 或类型不符合 {interface}"),
                    ));
                }
            }
            for (key, expected) in &self.funcs {
                if let Some(method) = key.strip_prefix(&format!("{interface}:")) {
                    let member = format!("{name}:{method}");
                    if self.classes.hidden.contains(&member)
                        || !self
                            .funcs
                            .get(&member)
                            .is_some_and(|sig| sig.args == expected.args && sig.ret == expected.ret)
                    {
                        return Err(self.at(
                            pos,
                            "E249",
                            &format!("方法 {method} 不符合 {interface}"),
                        ));
                    }
                }
            }
            self.classes.implements.insert((name.into(), interface));
        }
        self.generic.scope = old_scope;
        self.classes.active = None;
        Ok(())
    }
    pub(super) fn implements(&self, actual: &str, want: &str) -> bool {
        !self.classes.implements.is_empty()
            && self
                .classes
                .implements
                .contains(&(actual.into(), want.into()))
    }
    pub(super) fn access(&self, pos: usize, key: &str) -> R<()> {
        if self.classes.hidden.contains(key)
            && self.classes.active.as_deref() != key.split(['.', ':']).next()
        {
            return Err(self.at(pos, "E248", "private 成员只能在所属类内访问"));
        }
        Ok(())
    }
    pub(super) fn field(&self, pos: usize, key: &str) -> R<String> {
        self.access(pos, key)?;
        if self.classes.pending.contains(key) {
            return Err(self.at(pos, "E221", "构造函数读取了未初始化的字段"));
        }
        self.classes
            .fields
            .get(key)
            .cloned()
            .or_else(|| self.record_field(key))
            .or_else(|| ATTRS.get(key).map(|s| s.to_string()))
            .ok_or_else(|| self.at(pos, "E213", &format!("未登记字段 {key}")))
    }
    pub(super) fn assignment(&mut self, pos: usize, name: &str) -> R<Expr> {
        self.access(pos, name)?;
        if let Some(v) = self.vars.get(name) {
            return Ok(v.clone());
        }
        if let Some((obj, member)) = name.split_once('.') {
            let base = self
                .vars
                .get(obj)
                .ok_or_else(|| self.at(pos, "E201", "找不到对象"))?;
            let key = format!("{}.{member}", base.ty);
            self.access(pos, &key)?;
            let ty = self
                .classes
                .fields
                .get(&key)
                .cloned()
                .or_else(|| self.record_field(&key))
                .ok_or_else(|| self.at(pos, "E213", "库字段只读或对象没有此字段"))?;
            let first = self.classes.constructor
                && obj == "this"
                && self.depth == 1
                && self.classes.pending.contains(&key);
            if !first && (self.classes.readonly.contains(&key) || self.record_readonly(&key)) {
                return Err(self.at(pos, "E222", "只读字段只能在构造时赋值一次"));
            }
            return Ok(Expr {
                ty,
                code: format!("{}.{member}", base.code),
            });
        }
        self.vars
            .get(name)
            .cloned()
            .ok_or_else(|| self.at(pos, "E201", "请先用 let 声明变量"))
    }
    pub(super) fn mark_initialized(&mut self, name: &str) {
        if self.classes.constructor
            && self.depth == 1
            && let Some(field) = name.strip_prefix("this.")
        {
            self.classes
                .pending
                .remove(&format!("{}.{field}", self.vars["this"].ty));
        }
    }
}
