use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preflight_distinguishes_initial_objects_from_runtime_names() {
        let map = json!({"schemaVersion":1,"scripts":[{"name":"old"}],"players":[{"name":"P"}]});
        let mut spec = json!({"requires":{"players":["P"]},"assertions":[{"requirementId":"R"}]});
        let refs = [
            json!({"kind":"object","value":"later"}),
            json!({"kind":"waypoint","value":null}),
        ];
        let evidence = prepare(&mut spec, Some(&map), &refs).unwrap();
        assert_eq!(evidence["needsReview"].as_array().unwrap().len(), 2);
        assert_eq!(spec["mapWorld"]["scripts"], json!([]));
        assert_eq!(map["scripts"][0]["name"], "old");
        assert!(
            prepare(
                &mut spec,
                Some(&map),
                &[json!({"kind":"waypoint","value":"missing"})]
            )
            .is_err()
        );
        for kind in ["objects", "waypoints", "players"] {
            spec["requires"] = json!({kind:["missing"]});
            assert!(prepare(&mut spec, Some(&map), &[]).is_err());
        }
        for assertions in [
            json!([]),
            json!([{}]),
            json!([{"requirementId":" "}]),
            json!([{"requirementId":1}]),
        ] {
            assert!(prepare(&mut json!({"assertions":assertions}), Some(&map), &[]).is_err());
        }
    }

    #[test]
    fn legacy_success_or_incomplete_evidence_cannot_verify_world() {
        let spec = json!({"mapWorld":{},"assertions":[{"requirementId":"R"}]});
        let summary = json!({"kind":"summary","passed":true,"worldLoaded":true,"execution":"completed","verification":"passed"});
        for key in ["worldLoaded", "execution", "verification", "none"] {
            let mut e = summary.clone();
            e.as_object_mut().unwrap().remove(key);
            let mut report = json!({"status":"passed","events":[e]});
            let mut rows = vec![];
            evaluate(&spec, &mut report, true, &mut rows);
            assert_eq!(report["verification"] == "passed", key == "none");
            assert_eq!(rows.is_empty(), key == "none");
        }
        let mut report = json!({"status":"passed","events":[summary]});
        evaluate(&json!({"frames":1}), &mut report, true, &mut vec![]);
        assert_eq!(report["verification"], "unverified");
    }
}

fn present(map: &Value, kind: &str, name: &str) -> bool {
    map[kind]
        .as_array()
        .is_some_and(|items| items.iter().any(|item| item["name"] == name))
}

pub(super) fn prepare(
    spec: &mut Value,
    map: Option<&Value>,
    refs: &[Value],
) -> Result<Value, Value> {
    if !spec.is_object() {
        return Err(error("场景必须为 JSON 对象"));
    }
    let mut tagged = false;
    for check in spec["assertions"].as_array().into_iter().flatten() {
        if let Some(id) = check.get("requirementId") {
            if !id.as_str().is_some_and(|s| !s.trim().is_empty()) {
                return Err(error("requirementId 必须为非空字符串"));
            }
            tagged = true;
        }
    }
    if let Some(map) = map {
        spec["mapWorld"] = map.clone();
    }
    let Some(world) = spec.get_mut("mapWorld") else {
        if spec.get("requires").is_some() {
            return Err(error("requires 需要 --map-ir 或 mapWorld"));
        }
        return Ok(Value::Null);
    };
    if world["schemaVersion"] != 1 {
        return Err(error("mapWorld 必须为 MapIR v1 对象"));
    }
    world["scripts"] = json!([]);
    let world = &spec["mapWorld"];
    if let Some(required) = spec.get("requires") {
        for (kind, names) in required
            .as_object()
            .ok_or_else(|| error("requires 必须为对象"))?
        {
            if !matches!(kind.as_str(), "objects" | "players" | "waypoints") {
                return Err(error(format!("未知 requires.{kind}")));
            }
            for value in names
                .as_array()
                .ok_or_else(|| error(format!("requires.{kind} 必须为数组")))?
            {
                let name = value
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| error(format!("requires.{kind} 名称无效")))?;
                if !present(world, kind, name) {
                    return Err(error(format!("地图缺少 requires.{kind}: {name}")));
                }
            }
        }
    }
    let mut review = Vec::new();
    for row in refs {
        let kind = match row["kind"].as_str() {
            Some("waypoint") => "waypoints",
            Some("area") => "areas",
            Some("object") => "objects",
            _ => continue,
        };
        let reason = match row["value"].as_str() {
            None => "动态名称待复核",
            Some(name) if present(world, kind, name) => continue,
            Some(_) if kind == "objects" => "初始地图未找到，可能在运行时创建，待复核",
            Some(name) => {
                let mut e = error(format!("地图缺少 {kind}: {name}"));
                e["reference"] = row.clone();
                return Err(e);
            }
        };
        review.push(json!({"reference":row,"reason":reason}));
    }
    if !tagged {
        return Err(error(
            "地图验收每个场景至少需要一条带 requirementId 的业务断言",
        ));
    }
    Ok(json!({"requires":spec["requires"],"needsReview":review}))
}

pub(super) fn evaluate(spec: &Value, report: &mut Value, verified: bool, rows: &mut Vec<Value>) {
    let summary = report["events"]
        .as_array()
        .and_then(|events| events.last())
        .filter(|e| e["kind"] == "summary")
        .cloned()
        .unwrap_or_default();
    let mapped = spec.get("mapWorld").is_some();
    let loaded = summary["worldLoaded"] == true;
    let modern = mapped
        || spec["assertions"]
            .as_array()
            .is_some_and(|v| v.iter().any(|a| a.get("requirementId").is_some()));
    let count = spec["assertions"].as_array().map_or(0, Vec::len);
    let complete = summary["execution"] == "completed" && summary["verification"] == "passed";
    if report["status"] == "passed"
        && ((modern && (!complete || (mapped && !loaded)))
            || summary.get("execution").is_some() && summary["execution"] != "completed"
            || count > 0
                && summary.get("verification").is_some()
                && summary["verification"] != "passed")
    {
        rows.push(error(
            "RA3VM 未确认 worldLoaded、execution 或 verification，请核对场景并升级配套 VM",
        ));
        report["status"] = json!("failed");
    }
    report["worldLoaded"] = json!(loaded);
    report["execution"] = summary["execution"].clone();
    report["verification"] = json!(if count == 0 {
        "unverified"
    } else if summary["verification"] == "failed" {
        "failed"
    } else if complete && verified && report["status"] == "passed" {
        "passed"
    } else {
        "unverified"
    });
    report["requirementIds"] = json!(
        spec["assertions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|a| a["requirementId"].as_str())
            .collect::<std::collections::BTreeSet<_>>()
    );
}
