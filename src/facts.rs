//! Resolve static facts once, before the verifier and Lua backend diverge.
use super::*;
use context::{ProjectContext, invalid};
use std::collections::HashSet;

const TYPES: [(&str, &str); 7] = [
    ("Thing", "things"),
    ("Waypoint", "waypoints"),
    ("Player", "players"),
    ("Team", "teams"),
    ("Area", "areas"),
    ("NamedUnit", "namedUnits"),
    ("WaypointGroup", "waypointGroups"),
];

pub(super) fn validate(data: &Value) -> R<()> {
    for (kind, key, target) in [
        ("waypointGroups", "waypointIds", "waypoints"),
        ("namedUnits", "initialTeamId", "teams"),
        ("namedUnits", "thingId", "things"),
    ] {
        let ids: HashSet<_> = data[target]["items"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x["id"].as_str())
            .collect();
        for item in data[kind]["items"].as_array().into_iter().flatten() {
            let mut seen = HashSet::new();
            let refs = if key == "waypointIds" {
                item[key]
                    .as_array()
                    .ok_or_else(|| invalid("路径点组需要 waypointIds 数组"))?
                    .as_slice()
            } else if let Some(v) = item.get(key) {
                std::slice::from_ref(v)
            } else {
                continue;
            };
            for v in refs {
                let id = v
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| invalid(format!("{key} 需要有效 ID")))?;
                if !seen.insert(id) || (data[target]["complete"] == true && !ids.contains(id)) {
                    return Err(invalid(format!("{kind}.{key} 重复或引用无效 ID {id}")));
                }
            }
        }
    }
    Ok(())
}

impl ProjectContext {
    fn resolve_fact(&self, name: &str, args: &[String]) -> Result<Value, &'static str> {
        let unknown = "目录缺失、不完整或关系未记录，无法确定地图事实。请重新导出完整快照";
        let find = |kind: &str, value: &str| -> Result<Option<&Value>, &'static str> {
            let group = self.catalog(kind).ok_or(unknown)?;
            let item = group["items"]
                .as_array()
                .unwrap()
                .iter()
                .find(|v| v["value"] == value);
            if item.is_none() && group["complete"] != true {
                Err(unknown)
            } else {
                Ok(item)
            }
        };
        if let ("hasThing", [id]) = (name, args)
            && let Some(r) = self.resource_facts()
        {
            return r["things"][id].as_bool().map(Value::Bool).ok_or(unknown);
        }
        match (name, args) {
            ("waypointGroupCount", [group]) => {
                let g = find("waypointGroups", group)?.ok_or("找不到路径点组")?;
                let points = self.catalog("waypoints").ok_or(unknown)?;
                let ids: HashSet<_> = points["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| p["id"].as_str().unwrap())
                    .collect();
                let members = g["waypointIds"].as_array().unwrap();
                if self.catalog("waypointGroups").unwrap()["complete"] != true
                    || points["complete"] != true
                    || members.iter().any(|x| !ids.contains(x.as_str().unwrap()))
                {
                    return Err(unknown);
                }
                return Ok(json!(members.len()));
            }
            ("waypointInGroup", [point, group]) => {
                let w = find("waypoints", point)?.ok_or("路径点不存在")?;
                let g = find("waypointGroups", group)?.ok_or("路径点组不存在")?;
                return Ok(json!(
                    g["waypointIds"]
                        .as_array()
                        .ok_or(unknown)?
                        .contains(&w["id"])
                ));
            }
            ("initialUnitOwnedBy", [unit, player]) => {
                let u = find("namedUnits", unit)?.ok_or("单位不存在")?;
                let id = u.get("initialTeamId").ok_or(unknown)?;
                let team = self.catalog("teams").ok_or(unknown)?["items"]
                    .as_array()
                    .ok_or(unknown)?
                    .iter()
                    .find(|t| t["id"] == *id)
                    .ok_or(unknown)?;
                let owner = find("players", player)?.ok_or("玩家不存在")?;
                return Ok(json!(team.get("ownerId").ok_or(unknown)? == &owner["id"]));
            }
            ("teamOwnedBy" | "initialUnitOnTeam" | "initialUnitType", [a, b]) => {
                let (left, field, right) = match name {
                    "teamOwnedBy" => ("teams", "ownerId", "players"),
                    "initialUnitOnTeam" => ("namedUnits", "initialTeamId", "teams"),
                    _ => ("namedUnits", "thingId", "things"),
                };
                let x = find(left, a)?.ok_or("关系左侧资源不存在")?;
                let y = find(right, b)?.ok_or("关系右侧资源不存在")?;
                return Ok(json!(x.get(field).ok_or(unknown)? == &y["id"]));
            }
            _ => {}
        }
        for (singular, kind) in TYPES {
            if args.len() == 1 && name == format!("has{singular}") {
                return Ok(json!(find(kind, &args[0])?.is_some()));
            }
            if args.is_empty()
                && name == format!("{}Count", singular[..1].to_lowercase() + &singular[1..])
                && kind != "waypointGroups"
            {
                let g = self.catalog(kind).ok_or(unknown)?;
                if g["complete"] != true {
                    return Err(unknown);
                }
                return Ok(json!(g["items"].as_array().unwrap().len()));
            }
        }
        Err("未知 MapFacts 成员或参数数量不正确")
    }
}

pub(super) fn collect(p: &Parser<'_>) -> R<Vec<(usize, usize, String)>> {
    let mut out = vec![];
    let mut i = 0;
    while i + 1 < p.t.len() {
        if p.t[i].0 != "MapFacts"
            || p.t[i + 1].0 != "."
            || i > 0 && matches!(p.t[i - 1].0, "." | "?.")
        {
            i += 1;
            continue;
        }
        let start = i;
        let err = |msg: &str| p.at(start, "CTX201", msg);
        let ctx = p.context.ok_or_else(|| err("MapFacts 需要项目上下文"))?;
        let name = p.t[i + 2].0;
        i += 3;
        let mut args = Vec::new();
        if p.t.get(i).is_some_and(|t| t.0 == "(") {
            i += 1;
            loop {
                let s = p.t.get(i).map_or("", |t| t.0);
                let value = serde_json::from_str::<String>(s)
                    .map_err(|_| err("事实参数需要资源 value 字符串字面量"))?;
                args.push(value);
                i += 1;
                match p.t.get(i).map(|t| t.0) {
                    Some(")") => {
                        i += 1;
                        break;
                    }
                    Some(",") => i += 1,
                    _ => return Err(err("请检查事实参数和右括号")),
                }
            }
        }
        let value = ctx.resolve_fact(name, &args).map_err(err)?;
        out.push((start, i, value.to_string()));
    }
    Ok(out)
}
