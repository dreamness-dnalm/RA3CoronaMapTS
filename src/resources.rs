//! Resource annotations for string parameters supplement the typed host signatures.
//! Both the pre-proof scan and normal type checking use the same expression resolver.
use super::*;
use context::KINDS;
use std::collections::BTreeSet;

static EXTRA: LazyLock<HashMap<(&str, usize), &str>> = LazyLock::new(|| {
    include_str!("../stdlib/resources.txt")
        .lines()
        .map(|line| {
            let mut words = line.split_whitespace();
            (
                (
                    words.next().unwrap(),
                    words.next().unwrap().parse().unwrap(),
                ),
                words.next().unwrap(),
            )
        })
        .collect()
});
pub(super) fn resource_type(name: &str, index: usize, want: &str) -> Option<&'static str> {
    EXTRA.get(&(name, index)).copied().or_else(|| {
        want.trim_end_matches('?').split('|').find_map(|s| {
            KINDS
                .iter()
                .find(|(_, ty)| *ty == s.trim_end_matches("[]"))
                .map(|x| x.1)
        })
    })
}
pub(super) fn map_kind(name: &str, index: usize, want: &str, actual: &str) -> Option<&'static str> {
    match reference_kind(name, index, want) {
        Some("waypoints") => Some("waypoint"),
        Some("areas") => Some("area"),
        _ => match (name, index) {
            ("Unit:is_in_area", 0) => Some("area"),
            (
                "GetObjectByScriptName" | "UnitModule.from_name" | "UnitHelper.get_unit_from_name",
                0,
            ) => Some("object"),
            _ if want.contains("SystemUnitTable")
                && want.contains("string")
                && actual != "SystemUnitTable" =>
            {
                Some("object")
            }
            _ => None,
        },
    }
}
pub(super) fn reference_kind(name: &str, index: usize, want: &str) -> Option<&'static str> {
    match (name, index) {
        ("TextureModule.create_packed_texture_image", 0)
        | (
            "TopButtonModule.add_or_update_button"
            | "CustomButtonModule.create"
            | "CustomImageModule.create",
            1,
        ) => Some("textures"),
        ("AreaModule.is_unit_in_area" | "FogModule.reveal_area", 1) => Some("areas"),
        ("AudioModule.play_eva_sound", 2) => Some("strings"),
        ("CounterModule.show_counter" | "CounterModule.show_timer", 1) => Some("strings"),
        _ if want
            .trim_end_matches('?')
            .split('|')
            .any(|s| s.trim_end_matches("[]") == "UpgradeEnum") =>
        {
            Some("upgrades")
        }
        _ if want.contains("TextureEnum") => Some("textures"),
        _ => {
            let ty = resource_type(name, index, want)?;
            Some(KINDS.iter().find(|(_, k)| *k == ty)?.0)
        }
    }
}
pub(super) fn metadata(name: &str, params: &[&str]) -> Vec<Value> {
    params
        .iter()
        .enumerate()
        .filter_map(|(index, t)| {
            let kind = reference_kind(name, index, t)?;
            let ty = resource_type(name, index, t).unwrap_or(t);
            Some(json!({
                "function": name, "index": index, "kind": kind,
                "enum": ty, "array": t.contains("[]")
            }))
        })
        .collect()
}
type Span = (usize, usize);
impl Parser<'_> {
    // Split only at the current nesting level, retaining token positions for diagnostics.
    fn parts(&self, start: usize, end: usize) -> Vec<Span> {
        let mut depth = 0;
        let mut left = start;
        let mut parts = vec![];
        for i in start..end {
            match self.t[i].0 {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" if depth == 0 => {
                    if i > left {
                        parts.push((left, i))
                    }
                    return parts;
                }
                ")" | "]" | "}" => depth -= 1,
                "," | ";" if depth == 0 => {
                    if i > left {
                        parts.push((left, i))
                    }
                    left = i + 1;
                    if self.t[i].0 == ";" {
                        return parts;
                    }
                }
                _ => {}
            }
        }
        if left < end {
            parts.push((left, end))
        }
        parts
    }
    fn initializer(&self, pos: usize) -> Option<Span> {
        let mut depth = 0;
        for i in (0..pos).rev() {
            match self.t[i].0 {
                "}" => depth += 1,
                "{" if depth > 0 => depth -= 1,
                "let" | "const" if depth == 0 && self.t[i + 1].0 == self.t[pos].0 => {
                    if self.t[i].0 == "let" {
                        return None;
                    }
                    let eq = (i + 2..pos).find(|j| matches!(self.t[*j].0, "=" | ";"))?;
                    if self.t[eq].0 != "=" {
                        return None;
                    }
                    return self.parts(eq + 1, pos).first().copied();
                }
                _ => {}
            }
        }
        None
    }
    pub(super) fn resource_values(&self, span: Span, depth: usize) -> Vec<(usize, Option<String>)> {
        self.resolve_values::<false>(span, depth, true, &mut 4096)
    }
    pub(super) fn map_value(&self, span: Span) -> Option<String> {
        self.resolve_values::<true>(span, 0, false, &mut 4096)
            .pop()?
            .1
            .filter(|id| !id.is_empty())
    }
    fn resolve_values<const SINGLE: bool>(
        &self,
        (a, b): Span,
        depth: usize,
        allow_array: bool,
        budget: &mut usize,
    ) -> Vec<(usize, Option<String>)> {
        let unknown = || vec![(a, None)];
        if *budget == 0 {
            return unknown();
        }
        *budget -= 1;
        if a >= b || depth > 48 {
            return unknown();
        }
        // Only split the outer conditional. Keep unknown branches visible.
        let (mut nesting, mut questions, mut first) = (0, 0, 0);
        for i in a..b {
            match self.t[i].0 {
                "(" | "[" | "{" => nesting += 1,
                ")" | "]" | "}" => nesting -= 1,
                "?" if nesting == 0 => {
                    if SINGLE {
                        return unknown();
                    }
                    if questions == 0 {
                        first = i;
                    }
                    questions += 1;
                }
                ":" if nesting == 0 && questions > 0 => {
                    questions -= 1;
                    if questions == 0 {
                        let mut candidates = self.resolve_values::<SINGLE>(
                            (first + 1, i),
                            depth + 1,
                            allow_array,
                            budget,
                        );
                        candidates.extend(self.resolve_values::<SINGLE>(
                            (i + 1, b),
                            depth + 1,
                            allow_array,
                            budget,
                        ));
                        return candidates;
                    }
                }
                _ => {}
            }
        }
        let s = self.t[a].0;
        if b == a + 1 {
            if s == "nil" {
                return vec![];
            }
            if let Ok(v) = serde_json::from_str::<String>(s) {
                return vec![(a, Some(v))];
            }
            if let Some(span) = self.initializer(a) {
                return self
                    .resolve_values::<SINGLE>(span, depth + 1, allow_array, budget)
                    .into_iter()
                    .map(|(_, v)| (a, v))
                    .collect();
            }
        }
        // Restrict interprocedural resolution to a single literal return.
        // Never infer a value from an arbitrary body or a mutable binding.
        if b == a + 3 && self.t[a + 1].0 == "(" && self.t[a + 2].0 == ")" {
            for decl in self.t[..a].windows(11).rev() {
                if decl[0].0 == "function"
                    && decl[1].0 == s
                    && decl[2].0 == "("
                    && decl[3].0 == ")"
                    && decl[4].0 == ":"
                    && matches!(decl[5].0, "string" | "ThingEnum")
                    && decl[6].0 == "{"
                    && decl[7].0 == "return"
                    && decl[9].0 == ";"
                    && decl[10].0 == "}"
                    && let Ok(id) = serde_json::from_str::<String>(decl[8].0)
                {
                    return vec![(a, Some(id))];
                }
            }
        }
        if !SINGLE
            && b == a + 4
            && self.t[a + 1].0 == "["
            && self.t[a + 3].0 == "]"
            && let Ok(index) = self.t[a + 2].0.parse::<usize>()
            && let Some((start, end)) = self.initializer(a)
            && self.t[start].0 == "["
            && self.t[end - 1].0 == "]"
            && let Some(span) = self.parts(start + 1, end - 1).get(index)
        {
            return self
                .resolve_values::<SINGLE>(*span, depth + 1, false, budget)
                .into_iter()
                .map(|(_, v)| (a, v))
                .collect();
        }
        if (KINDS.iter().any(|(_, t)| *t == s) || matches!(s, "UpgradeEnum" | "ButtonTextureEnum"))
            && ((b == a + 3 && self.t[a + 1].0 == ".")
                || (b == a + 4
                    && self.t[a + 1].0 == "["
                    && self.t[a + 3].0 == "]"
                    && self.t[a + 2].0.starts_with('"')))
        {
            let decoded;
            let key = if b == a + 4 {
                let Ok(v) = serde_json::from_str::<String>(self.t[a + 2].0) else {
                    return vec![(a, None)];
                };
                decoded = v;
                decoded.as_str()
            } else {
                self.t[a + 2].0
            };
            if let Some(item) = self.context.and_then(|c| c.member(s, key)) {
                return vec![(a, Some(item["value"].as_str().unwrap().into()))];
            }
            if let Some(value) = enum_opt::resource_value(s, key) {
                return vec![(a, Some(value))];
            }
        }
        if s == "("
            && self.t[b - 1].0 == ")"
            && self.parts(a + 1, b).first().is_some_and(|x| x.1 == b - 1)
        {
            return self.resolve_values::<SINGLE>((a + 1, b - 1), depth + 1, allow_array, budget);
        }
        if allow_array && s == "[" && self.t[b - 1].0 == "]" {
            return self
                .parts(a + 1, b - 1)
                .into_iter()
                .flat_map(|span| self.resolve_values::<SINGLE>(span, depth + 1, false, budget))
                .collect();
        }
        unknown()
    }

    pub(super) fn dependencies(&self) -> R<Value> {
        let host = HOST.as_ref().map_err(Clone::clone)?;
        let mut things = BTreeSet::new();
        let mut unresolved = vec![];
        let mut references = vec![];
        let mut seen = BTreeSet::new();
        let mut record = |span: Span, name: &str, index: usize| {
            for (pos, id) in self.resource_values(span, 0) {
                if !seen.insert((pos, id.clone())) && name == "ThingEnum" {
                    continue;
                }
                let mut r = self.at(pos, "CTX103", "无法静态确认 ThingEnum 的值");
                r["function"] = json!(name);
                r["index"] = json!(index);
                if let Some(id) = id {
                    r.as_object_mut().unwrap().remove("code");
                    r.as_object_mut().unwrap().remove("message");
                    r["value"] = json!(id);
                    things.insert(id);
                    references.push(r)
                } else {
                    unresolved.push(r)
                }
            }
        };
        let end = self.t.len() - 1;
        let mut typed = BTreeSet::new();
        for i in 0..end {
            let token = self.t[i].0;
            if matches!(token, "const" | "let")
                && i + 4 < end
                && self.t[i + 2].0 == ":"
                && self.t[i + 3].0 == "ThingEnum"
                && let Some(eq) = (i + 4..end).find(|j| matches!(self.t[*j].0, "=" | ";"))
                && self.t[eq].0 == "="
                && let Some(span) = self.parts(eq + 1, end).first()
            {
                typed.insert(self.t[i + 1].0);
                record(*span, "ThingEnum", 0)
            }
            if typed.contains(token) && i + 1 < end {
                let eq = if self.t[i + 1].0 == "[" {
                    (i + 2..end)
                        .find(|j| matches!(self.t[*j].0, "]" | ";"))
                        .map_or(end, |j| j + 1)
                } else {
                    i + 1
                };
                if eq < end
                    && self.t[eq].0 == "="
                    && let Some(span) = self.parts(eq + 1, end).first()
                {
                    record(*span, "ThingEnum", 0)
                }
            }
            if token != "(" || i == 0 {
                continue;
            }
            let method = self.t[i - 1].0;
            let dotted = i >= 3 && matches!(self.t[i - 2].0, "." | "?.");
            let mut name = if dotted {
                format!("{}.{method}", self.t[i - 3].0)
            } else {
                method.to_owned()
            };
            if matches!(
                name.as_str(),
                "MapFacts.hasThing" | "MapFacts.initialUnitType"
            ) {
                let index = usize::from(name.ends_with("Type"));
                if let Some(span) = self.parts(i + 1, end).get(index) {
                    record(*span, &name, index)
                }
                continue;
            }
            if dotted && !host.contains_key(&name) {
                let Some(key) = host.keys().find(|k| {
                    k.split_once(':').is_some_and(|(_, m)| m == method)
                        && host[*k]
                            .args
                            .iter()
                            .enumerate()
                            .any(|(j, t)| resource_type(k, j, t) == Some("ThingEnum"))
                }) else {
                    continue;
                };
                name = key.clone();
            }
            if let Some(sig) = host.get(&name) {
                for (index, t) in sig.args.iter().enumerate() {
                    if resource_type(&name, index, t) == Some("ThingEnum")
                        && let Some(span) = self.parts(i + 1, end).get(index)
                    {
                        record(*span, &name, index)
                    }
                }
            }
        }
        // Also track members stored without a resource annotation.
        for i in 0..end.saturating_sub(2) {
            if self.t[i].0 == "ThingEnum" && self.t[i + 1].0 == "." {
                record((i, i + 3), "ThingEnum", 0);
            } else if self.t[i].0 == "ThingEnum"
                && self.t[i + 1].0 == "["
                && self.t.get(i + 3).is_some_and(|t| t.0 == "]")
                && self.t[i + 2].0.starts_with('"')
            {
                record((i, i + 4), "ThingEnum", 0);
            }
        }
        Ok(
            json!({"schemaVersion":1,"things":things,"unresolved":unresolved,"references":references}),
        )
    }
}
