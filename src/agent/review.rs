use super::*;
use corona::Program;
use std::collections::BTreeSet;

fn lint(p: &Program) -> Vec<Value> {
    // Propagate only unguarded direct calls from frame. Callback dispatch is a separate context.
    let mut hot = BTreeSet::new();
    loop {
        let n = hot.len();
        for c in &p.user_calls {
            if c["depth"] == 1
                && (c["execution"] == "frame"
                    || c["execution"] == "function"
                        && hot.contains(c["caller"].as_str().unwrap_or("")))
            {
                hot.insert(c["api"].as_str().unwrap());
            }
        }
        if n == hot.len() {
            break;
        }
    }
    let mut out = vec![];
    for c in &p.effects {
        let name = c["api"].as_str().unwrap();
        let repeated = c["loop"] == true
            || c["depth"] == 1
                && (c["execution"] == "frame"
                    || c["execution"] == "function"
                        && hot.contains(c["caller"].as_str().unwrap_or("")));
        let effect = |tag: &str| c["effects"].as_array().unwrap().iter().any(|e| e == tag);
        let event = c["event"]
            .as_str()
            .unwrap_or("")
            .trim_matches('"')
            .trim_start_matches("EventSys_EventType.");
        let (code, msg) = match name {
            "EventSys.subscribe"
                if matches!(
                    event,
                    "TOP_BUTTON_CLICK"
                        | "CUSTOM_BUTTON_CLICK"
                        | "UNIT_TOP_BUTTON_CLICK"
                        | "DIALOG_CHOICE_CLICK"
                        | "CHAT_MESSAGE"
                        | "UNIT_CREATE"
                        | "UNIT_DIE"
                        | "UPGRADE_COMPLETE"
                        | "MISSION_HOTSPOT"
                ) && !p.effects.iter().any(|a| {
                    a["api"] == "EventSys.take_over_engine_event"
                        && a["enable"] != "false"
                        && (a["event"] == "nil" || a["event"] == c["event"])
                }) =>
            {
                ("L107", "订阅了引擎事件，但未找到对应接管调用")
            }
            "EventSys.emit"
                if c["depth"] == 1
                    && c["execution"] == "function"
                    && p.effects.iter().any(|a| {
                        a["api"] == "EventSys.subscribe"
                            && a["handler"] == c["caller"]
                            && a["event"] == c["event"]
                    }) =>
            {
                ("L108", "回调无条件再次投递同名事件，可能逐帧自触发")
            }
            "EventSys.process_frame" | "EventSys._dispatch_one" => {
                ("L102", "手动派发可能打乱事件帧序")
            }
            _ if !repeated => continue,
            "EventSys.subscribe"
            | "EventSys.take_over_engine_event"
            | "SchedulerModule.call_every_x_frame"
            | "SchedulerModule.delay_call" => ("L101", "重复注册可能积累订阅或定时任务"),
            _ if effect("ui") => ("L104", "高频创建或刷新界面"),
            _ if effect("random") => ("L105", "高频随机调用影响同步和可复现性"),
            _ if effect("enqueueEvent") && c["loop"] == true => ("L106", "循环内连续投递事件"),
            "CounterModule.set_counter_value" => continue,
            _ if effect("writeState")
                || name.starts_with("UnitCreateHelper.create_")
                || name.starts_with("MoneyModule.set_") =>
            {
                ("L103", "循环或无条件逐帧修改游戏状态")
            }
            _ => continue,
        };
        out.push(diagnostic(
            c.clone(),
            code,
            "warning",
            &format!("{name} {msg}"),
            advice(code).unwrap(),
        ));
    }
    out
}
fn stages() -> Value {
    json!({"check":"skipped","resources":"skipped","lint":"skipped","proof":"skipped","simulation":"skipped","build":"skipped","runtime":"unverified"})
}
pub fn failure(d: Value) -> Value {
    let mut s = stages();
    s["check"] = json!("failed");
    let code = d["code"].as_str().unwrap_or("");
    if code.starts_with("CTX") || code.starts_with("RES") {
        s["resources"] = json!("failed")
    }
    if code.starts_with("E3") {
        s["proof"] = json!("failed")
    }
    json!({"ok":false,"stages":s,"diagnostics":[d]})
}
fn status(rows: &[Value], strict: bool) -> &'static str {
    if rows
        .iter()
        .any(|v| v["severity"] == "error" || strict && v["severity"] == "warning")
    {
        "failed"
    } else if rows.is_empty() {
        "passed"
    } else {
        "warning"
    }
}
// Only the terminal VM summary identifies the session that actually ran the script.
// Re-opening the pipe or re-reading the input snapshot would observe a different instant.
fn compare_resources(
    expected: &Value,
    report: &mut Value,
    rows: &mut Vec<Value>,
    strict: bool,
) -> Value {
    let actual = report["events"]
        .as_array()
        .and_then(|events| events.last())
        .filter(|event| event["kind"] == "summary")
        .map_or(&Value::Null, |event| &event["resourceProvider"]);
    let mut missing = false;
    let mut changed = vec![];
    let mut evidence = json!({"static":{},"vm":{}});
    for key in ["modFingerprint", "revision"] {
        let known = |v: &Value| v.as_str().is_some_and(|s| !s.trim().is_empty());
        evidence["static"][key] = expected[key].clone();
        evidence["vm"][key] = actual[key].clone();
        if !known(&expected[key]) || !known(&actual[key]) {
            missing = true;
        } else if expected[key] != actual[key] {
            changed.push(key);
        }
    }
    let state = if !changed.is_empty() {
        evidence["changed"] = json!(changed);
        rows.push(diagnostic(
            evidence.clone(),
            "RES202",
            "error",
            "静态查询与 RA3VM 实际使用的 MOD 指纹或修订不一致",
            "核对编辑器环境，使用同一份按需快照重新验证",
        ));
        report["status"] = json!("failed");
        "mismatch"
    } else if missing {
        rows.push(diagnostic(
            evidence.clone(),
            "RES203",
            if strict { "error" } else { "warning" },
            "RA3VM 摘要缺少有效的 MOD 指纹或修订，跨阶段一致性未验证",
            "使用在 summary.resourceProvider 返回版本信息的配套 RA3VM",
        ));
        if report["status"] == "passed" {
            report["status"] = json!("unverified");
        }
        "unverified"
    } else {
        "verified"
    };
    evidence["status"] = json!(state);
    evidence
}

pub fn report(
    session: &CompilerSession,
    mut p: Program,
    catalog: &Catalog,
    context: Value,
    op: &str,
    strict: bool,
    engine: simulation::Engine,
) -> Result<Value, Value> {
    let mut rows: Vec<_> = p.warnings.iter().cloned().map(enrich).collect();
    let mut s = stages();
    s["check"] = json!("passed");
    if op != "lint" {
        rows.extend(catalog.diagnostics(&p));
        if let Some(items) = context["modResources"]["items"].as_array() {
            for item in items {
                if item["exists"].is_null() {
                    continue;
                }
                for r in p
                    .resource_refs
                    .iter()
                    .filter(|r| r["kind"] == "things" && r["value"] == item["id"])
                {
                    rows.retain(|d| {
                        !(matches!(d["code"].as_str(), Some("RES103" | "CTX103"))
                            && (d["kind"] == "things" || d["resourceKind"] == "things")
                            && ["file", "line", "column"].iter().all(|k| d[*k] == r[*k]))
                    });
                    if item["exists"] == false {
                        rows.push(diagnostic(
                            r.clone(),
                            "RES101",
                            "error",
                            &format!("MOD 未收录 {}", item["id"]),
                            "核对 MOD 指纹与模板 ID",
                        ));
                    }
                }
            }
        }
        s["resources"] = json!(status(&rows, false));
    }
    if op != "resource" {
        let warnings = lint(&p);
        s["lint"] = json!(status(&warnings, strict));
        rows.extend(warnings);
    }
    let mut v = json!({"entry":context["entry"],"strict":strict});
    if matches!(engine, simulation::Engine::Suite(..)) {
        v["worldLoaded"] = json!(false);
        v["verification"] = json!("unverified");
    }
    if matches!(op, "inspect" | "validate") {
        v["context"] = context;
        v["sources"] = json!(p.sources);
        v["references"] = json!(p.resource_refs);
        v["report"] = commands::report(&p);
        v["coverage"] = commands::coverage(&p, &[])?;
        s["proof"] = json!(if p.cases == 0 && p.checks.is_empty() {
            "not_applicable"
        } else {
            "passed"
        });
    }
    if op == "validate" {
        let compare = !matches!(&engine, simulation::Engine::Builtin(_))
            && v["context"]["modResources"].is_object();
        if compare {
            s["resourceConsistency"] = json!("unverified");
        }
        let cfg = &v["context"]["project"];
        if cfg["proof"]["strict"] == true {
            let mut cores = vec![];
            if let Some(core) = cfg["proof"].get("core") {
                for item in core
                    .as_array()
                    .ok_or_else(|| corona::context::invalid("proof.core 需要数组"))?
                {
                    let path = Path::new(cfg["base"].as_str().unwrap_or("")).join(
                        item.as_str()
                            .ok_or_else(|| corona::context::invalid("core 需要路径"))?,
                    );
                    cores.push(
                        fs::canonicalize(&path).map_err(
                            |e| json!({"code":"E341","file":path,"message":e.to_string()}),
                        )?,
                    );
                }
            }
            let coverage = commands::coverage(&p, &cores)?;
            if coverage["total"] == 0 || coverage["total"] != coverage["covered"] {
                s["proof"] = json!("failed");
                rows.push(enrich(json!({"code":"E340","message":"项目严格构建要求所有核心函数具有已验证契约","coverage":coverage})));
            }
        }
        if s["proof"] != "failed" {
            if let simulation::Engine::Builtin(frames) = engine {
                v["simulation"] = json!({"engine":"builtin"});
                v["frames"] = json!(frames);
                s["simulation"] = match corona::verify_program(&p, frames) {
                    Ok(()) => json!("passed"),
                    Err(e) => {
                        rows.push(enrich(e));
                        json!("failed")
                    }
                };
            }
            let map_refs = std::mem::take(&mut p.map_refs);
            s["build"] = match assemble(p, false, session) {
                Ok((files, info)) => {
                    v["build"] = json!({"mode":"memory","files":files.len(),"manifestSha256":info["manifestSha256"]});
                    if let simulation::Engine::Suite(mut vm, paths) = engine {
                        v["build"]["mode"] = json!("temporary");
                        let mut reports = Vec::new();
                        for path in paths {
                            let start = rows.len();
                            vm.set_scenario(path.clone());
                            let mut report = vm.run(files.clone(), &mut rows, &map_refs).unwrap_or_else(|e| {
                                rows.push(enrich(e));
                                json!({"scenario":path,"status":"failed","worldLoaded":false,"verification":"unverified"})
                            });
                            if strict && report["assertions"]["status"] == "none" {
                                rows.push(enrich(json!({"code":"AG005","message":"严格验证要求每个场景至少执行一条断言"})));
                                report["status"] = json!("failed");
                            }
                            if strict
                                && report["coverage"]["status"] == "unavailable"
                                && report["status"] == "passed"
                            {
                                rows.push(enrich(
                                    json!({"code":"AG006","message":"无法确认 RA3VM 能力覆盖"}),
                                ));
                                report["status"] = json!("unsupported");
                            }
                            if compare {
                                let evidence = compare_resources(
                                    &v["context"]["modResources"],
                                    &mut report,
                                    &mut rows,
                                    strict,
                                );
                                if evidence["status"] == "mismatch" {
                                    s["resources"] = json!("failed");
                                }
                                report["resourceConsistency"] = evidence;
                            }
                            for row in &mut rows[start..] {
                                row["scenario"] = json!(path);
                                row["scenarioIndex"] = json!(reports.len());
                            }
                            if report["status"] != "passed" && report["verification"] == "passed" {
                                report["verification"] = json!("unverified");
                            }
                            reports.push(report);
                        }
                        // Only decoded VM responses establish that a scenario ran.
                        if reports.iter().any(|r| r["executable"].is_string()) {
                            v["build"]["buildInfoSha256"] =
                                json!(corona::digest(&files[Path::new("build-info.json")]));
                            v["build"]["sourceMapSha256"] = info["sourceMapSha256"].clone();
                            v["build"]["variant"] = json!("normal");
                        }
                        summarize(&mut v, &mut s, reports, compare);
                    } else if let simulation::Engine::External(vm) = engine {
                        v["build"]["mode"] = json!("temporary");
                        match vm.run(files, &mut rows, &map_refs) {
                            Ok(mut report) => {
                                if compare {
                                    let evidence = compare_resources(
                                        &v["context"]["modResources"],
                                        &mut report,
                                        &mut rows,
                                        strict,
                                    );
                                    s["resourceConsistency"] = evidence["status"].clone();
                                    if evidence["status"] == "mismatch" {
                                        s["resources"] = json!("failed");
                                    }
                                    report["resourceConsistency"] = evidence;
                                }
                                s["simulation"] = report["status"].clone();
                                v["simulation"] = report
                            }
                            Err(e) => {
                                rows.push(enrich(e));
                                s["simulation"] = json!("failed")
                            }
                        }
                    }
                    json!("passed")
                }
                Err(e) => {
                    rows.push(enrich(e));
                    json!("failed")
                }
            };
        }
    }
    v["ok"] = json!(status(&rows, false) != "failed" && s["lint"] != "failed");
    if v["ok"] != true && v["verification"] == "passed" {
        v["verification"] = json!("unverified");
    }
    v["stages"] = s;
    v["diagnostics"] = json!(rows);
    Ok(v)
}

fn summarize(v: &mut Value, stages: &mut Value, reports: Vec<Value>, compare: bool) {
    let status = ["failed", "unsupported", "unverified"]
        .into_iter()
        .find(|state| reports.iter().any(|r| r["status"] == *state))
        .unwrap_or("passed");
    stages["simulation"] = json!(status);
    if compare {
        stages["resourceConsistency"] = json!(
            ["mismatch", "unverified"]
                .into_iter()
                .find(|state| reports
                    .iter()
                    .any(|r| r["resourceConsistency"]["status"] == *state))
                .unwrap_or("verified")
        );
    }
    let mut requested = 0;
    let mut passed = 0;
    for report in &reports {
        let n = report["assertions"]["requested"].as_u64().unwrap_or(0);
        requested += n;
        if report["assertions"]["status"] == "passed" {
            passed += n;
        }
    }
    let mut coverage = json!({"status":if reports.iter().all(|r| r["coverage"]["status"]=="listed") {"listed"} else {"unverified"}});
    for key in ["known", "unknown", "dynamic"] {
        let items = reports
            .iter()
            .filter_map(|r| r["coverage"][key].as_array())
            .flatten()
            .filter_map(Value::as_str)
            .collect::<std::collections::BTreeSet<_>>();
        coverage[key] = json!(items);
    }
    v["simulation"] = json!({"engine":"ra3vm","status":status,"total":reports.len(),
        "passed":reports.iter().filter(|r|r["status"]=="passed").count(),
        "assertions":{"requested":requested,"passed":passed},"coverage":coverage});
    v["worldLoaded"] =
        json!(!reports.is_empty() && reports.iter().all(|r| r["worldLoaded"] == true));
    v["verification"] = json!(if reports.iter().any(|r| r["verification"] == "failed") {
        "failed"
    } else if !reports.is_empty() && reports.iter().all(|r| r["verification"] == "passed") {
        "passed"
    } else {
        "unverified"
    });
    v["scenarios"] = Value::Array(reports);
}

#[test]
fn suite_merges_coverage_without_masking_unknown_calls() {
    let mut v = json!({});
    let mut stages = json!({});
    let report = json!({"status":"unsupported","coverage":{"status":"unverified",
        "known":["hostFunctions:GetFrame"],"unknown":["actions:UNKNOWN"],"dynamic":["main/a.lua:2:ExecuteAction"]}});
    summarize(&mut v, &mut stages, vec![report.clone(), report], false);
    assert_eq!(stages["simulation"], "unsupported");
    assert_eq!(
        v["simulation"]["coverage"]["unknown"],
        json!(["actions:UNKNOWN"])
    );
    assert_eq!(
        v["simulation"]["coverage"]["dynamic"],
        json!(["main/a.lua:2:ExecuteAction"])
    );
    assert_eq!(v["simulation"]["coverage"]["status"], "unverified");
}
