use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub type Snapshot = BTreeMap<String, Value>;
fn protected(tokens: &[&str]) -> Vec<String> {
    let mut out = vec![];
    for (i, w) in tokens.iter().enumerate() {
        if matches!(
            *w,
            "requires" | "ensures" | "invariant" | "decreases" | "assert"
        ) {
            let end = tokens[i..]
                .iter()
                .position(|x| *x == ";")
                .unwrap_or(tokens.len() - i);
            out.push(tokens[i..i + end].join(" "));
        }
    }
    out
}
pub fn record(file: &str, src: &str, items: &mut Snapshot) {
    let tokens = syntax::tokens(src);
    let words: Vec<_> = tokens.iter().map(|x| x.0).collect();
    let mut i = 0;
    let mut rest = vec![];
    let mut last = 0;
    let aliases: Vec<_> = words
        .windows(3)
        .filter(|w| w[1] == "as")
        .map(|w| [w[0], w[2]])
        .collect();
    let mut depth = 0usize;
    while i < words.len() {
        let kind = words[i];
        if depth != 0
            || !matches!(kind, "function" | "model" | "prove" | "class")
            || !words
                .get(i + 1)
                .is_some_and(|s| s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_'))
            || i > 0 && matches!(words[i - 1], "declare" | ":" | ".")
        {
            match kind {
                "{" => depth += 1,
                "}" => depth = depth.saturating_sub(1),
                _ => (),
            }
            rest.push(kind);
            i += 1;
            continue;
        }
        let Some(open) = (i..words.len()).find(|j| words[*j] == "{") else {
            break;
        };
        let mut j = open + 1;
        let mut level = 1;
        while j < words.len() && level > 0 {
            match words[j] {
                "{" => level += 1,
                "}" => level -= 1,
                _ => (),
            }
            j += 1;
        }
        if level > 0 {
            break;
        }
        let name = words[i + 1];
        let key = format!("{file}#{kind}:{name}");
        let start = tokens[i].1;
        let req: Vec<_> = src[last..start]
            .lines()
            .filter_map(|l| l.trim().strip_prefix("// @requirement "))
            .map(str::trim)
            .collect();
        last = tokens[j - 1].1 + 1;
        let head = words[i..open].join(" ");
        let body = words[open..j].join(" ");
        let guards = protected(&words[open..j]);
        let spec = matches!(kind, "prove" | "model")
            || !guards.is_empty()
            || !req.is_empty()
            || words[i..open]
                .iter()
                .any(|s| matches!(*s, "requires" | "ensures" | "int"));
        let entry = json!({"name":name,"kind":kind,"header":head,"body":body,"guards":guards,"requirements":req,"protected":spec});
        let mut unique = key.clone();
        let mut n = 1;
        while items.contains_key(&unique) {
            n += 1;
            unique = format!("{key}:{n}");
        }
        items.insert(unique, entry);
        i = j;
    }
    let guards = protected(&rest);
    items.insert(format!("{file}#module"),json!({"kind":"module","aliases":aliases,"name":file,"body":rest.join(" "),"guards":guards,"protected":!guards.is_empty()}));
}
pub fn diff(old: &Snapshot, new: &Snapshot) -> Value {
    let mut changes = vec![];
    let mut changed = BTreeSet::new();
    let mut blocked = false;
    for key in old.keys().chain(new.keys()).collect::<BTreeSet<_>>() {
        let a = old.get(key);
        let b = new.get(key);
        if a == b {
            continue;
        }
        let mut detail = Value::Null;
        let mut reject = false;
        let status = match (a, b) {
            (None, Some(_)) => "added",
            (Some(x), None) => {
                reject = x["protected"] == true;
                "removed"
            }
            (Some(x), Some(y)) => {
                if x["protected"] != true {
                    "changed"
                } else if x["requirements"] != y["requirements"]
                    || x["guards"] != y["guards"]
                    || matches!(x["kind"].as_str(), Some("class" | "prove" | "model"))
                {
                    reject = true;
                    "reviewRequired"
                } else if x["header"] != y["header"] {
                    match verify::refinement(
                        x["header"].as_str().unwrap_or(""),
                        y["header"].as_str().unwrap_or(""),
                    ) {
                        Ok(()) if y["protected"] == true => "refinedOrEquivalent",
                        result => {
                            reject = true;
                            detail = result.err().unwrap_or_default();
                            match detail["code"].as_str() {
                                Some("E345") => "strongerPrecondition",
                                Some("E346") => "weakerPostcondition",
                                _ => "reviewRequired",
                            }
                        }
                    }
                } else {
                    "implementationChanged"
                }
            }
            _ => unreachable!(),
        };
        blocked |= reject;
        let entry = a.or(b).unwrap();
        changed.insert(entry["name"].as_str().unwrap_or("").to_string());
        changes.push(
            json!({"id":key,"status":status,"blocked":reject,"detail":detail,"before":a,"after":b}),
        );
    }
    // Conservative name-based transitive impact, including removed dependencies.
    let mut impacted = BTreeSet::new();
    loop {
        let count = changed.len();
        for (id, v) in old.iter().chain(new.iter()) {
            if let Some(aliases) = v["aliases"].as_array() {
                for alias in aliases {
                    if let (Some(old), Some(new)) = (alias[0].as_str(), alias[1].as_str())
                        && changed.contains(old)
                    {
                        changed.insert(new.to_owned());
                    }
                }
            }
            let name = v["name"].as_str().unwrap_or("");
            if changed.contains(name)
                || ["header", "body"].iter().any(|k| {
                    v[*k]
                        .as_str()
                        .unwrap_or("")
                        .split_whitespace()
                        .any(|s| changed.contains(s))
                })
            {
                changed.insert(name.to_string());
                if v["protected"] == true {
                    impacted.insert(id);
                }
            }
        }
        if changed.len() == count {
            break;
        }
    }
    json!({"changes":changes,"impacted":impacted,"blocked":blocked})
}
