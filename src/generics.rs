use super::*;
type Bindings = HashMap<String, String>;
#[derive(Default)]
pub(super) struct Generics {
    pub scope: Bindings,
    pub types: HashMap<String, Vec<String>>,
    pub functions: HashMap<String, Vec<String>>,
    serial: usize,
}
impl Parser<'_> {
    pub(super) fn begin_type(&mut self, name: &str) -> R<Bindings> {
        let saved = self.generic.scope.clone();
        if self.peek() == "<" {
            let keys = self.type_parameters()?;
            self.generic.types.insert(name.into(), keys);
        }
        Ok(saved)
    }
    pub(super) fn type_parameters(&mut self) -> R<Vec<String>> {
        self.need("<")?;
        let mut keys = vec![];
        loop {
            let name = self.id()?;
            self.generic.serial += 1;
            let key = format!("#T{}#", self.generic.serial);
            if self
                .generic
                .scope
                .insert(name.into(), key.clone())
                .is_some()
            {
                return Err(self.err("E255", "类型参数重复"));
            }
            keys.push(key);
            if !self.eat(",") {
                break;
            }
        }
        self.close_type()?;
        Ok(keys)
    }
    fn close_type(&mut self) -> R<()> {
        if self.peek() == ">=" {
            self.t[self.i] = ("=", self.t[self.i].1 + 1);
            Ok(())
        } else {
            self.need(">")
        }
    }
    pub(super) fn type_arguments(&mut self, keys: &[String]) -> R<Bindings> {
        self.need("<")?;
        let mut bindings = Bindings::new();
        for (index, key) in keys.iter().enumerate() {
            if index > 0 {
                self.need(",")?;
            }
            let ty = self.ty()?;
            if ty.contains('|') || ty == "nil" {
                return Err(self.err("E255", "基础泛型需要单一非空类型"));
            }
            bindings.insert(key.clone(), ty);
        }
        self.close_type()?;
        Ok(bindings)
    }
    pub(super) fn substitute(&mut self, t: &str, args: &Bindings) -> String {
        if args.is_empty() {
            return t.into();
        }
        if t.starts_with("#fn")
            && let Some(sig) = self.funcs.get(t).cloned()
        {
            let sig = self.specialize_sig(sig, args);
            return self.signature(sig);
        }
        let mut result = t.to_owned();
        for (key, value) in args {
            result = result.replace(key, value);
        }
        result
    }
    fn specialize_sig(&mut self, mut sig: Sig, args: &Bindings) -> Sig {
        sig.ret = self.substitute(&sig.ret, args);
        for ty in &mut sig.args {
            *ty = self.substitute(ty, args);
        }
        sig
    }
    // Only types are specialized. All instances use the same Lua tag and method table.
    pub(super) fn specialize_type(&mut self, name: &str) -> R<String> {
        let keys = self.generic.types[name].clone();
        let args = self.type_arguments(&keys)?;
        let suffix = keys
            .iter()
            .map(|k| args[k].as_str())
            .collect::<Vec<_>>()
            .join(";");
        let ty = format!("{name}<{suffix}>");
        if let Some(alias) = self.records.aliases.get(name).cloned() {
            return Ok(self.substitute(&alias, &args));
        }
        if let Some(mut fields) = self.records.shapes.get(name).cloned() {
            for (k, v) in &mut fields {
                *v = self.substitute(v, &args);
                if self.records.readonly.contains(&format!("{name}.{k}")) {
                    self.records.readonly.insert(format!("{ty}.{k}"));
                }
            }
            self.records.shapes.insert(ty.clone(), fields);
        }
        let contracts = self
            .classes
            .implements
            .iter()
            .filter(|(class, _)| class == name)
            .map(|(_, interface)| interface.clone())
            .collect::<Vec<_>>();
        for interface in contracts {
            let contract = self.substitute(&interface, &args);
            self.classes.implements.insert((ty.clone(), contract));
        }
        let prefix = format!("{name}.");
        let fields = self
            .classes
            .fields
            .iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect::<Vec<_>>();
        for (key, value) in fields {
            let concrete = key.replacen(name, &ty, 1);
            if self.classes.readonly.contains(&key) {
                self.classes.readonly.insert(concrete.clone());
            }
            if self.classes.hidden.contains(&key) {
                self.classes.hidden.insert(concrete.clone());
            }
            let actual = self.substitute(&value, &args);
            self.classes.fields.insert(concrete, actual);
        }
        let prefix = format!("{name}:");
        let methods = self
            .funcs
            .iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect::<Vec<_>>();
        for (key, sig) in methods {
            let mut actual = self.specialize_sig(sig, &args);
            if actual.ret == name {
                actual.ret = ty.clone();
            }
            let concrete = key.replacen(name, &ty, 1);
            if self.classes.hidden.contains(&key) {
                self.classes.hidden.insert(concrete.clone());
            }
            self.funcs.insert(concrete, actual);
        }
        Ok(ty)
    }
}
