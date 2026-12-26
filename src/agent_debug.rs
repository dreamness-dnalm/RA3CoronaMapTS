//! Opt-in tracing of direct calls in generated map scripts, before artifact hashing.
use crate::logs;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

// Only match the beginning of a statement. Never hoist a call from an expression,
// substitute its arguments or put a statement after a Lua 4 return.
static CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
    r"^(?:(?:(?:local )?[A-Za-z_]\w* = |return )(?:ra3ts_first\()?)?",
    r"(EventSys\.(?:emit|subscribe|unsubscribe|take_over_engine_event|watch_mission_hotspot)|",
    r"MoneyModule\.(?:add|set)_player_money|PowerModule\.set_base_power|UnitCreateHelper\.create_\w+|",
    r"CustomButtonModule\.(?:create|set_enable|set_visible)|",
    r"UnitModule\.create_\w+|GameModule\.game_over_\w+|TopButtonModule\.(?:add_or_update_button|set_button_enabled)|",
    r"DialogModule\.(?:show|hide)_\w+|ExecuteAction)\("
)).unwrap()
});

const PER_FRAME: usize = 8;
const TOTAL: usize = 512;
const INIT_INCOMPLETE: &str = "RA3TS_INIT_INCOMPLETE";

fn init_print(line: &str, id: &str) -> Option<String> {
    if !line.contains(INIT_INCOMPLETE) {
        return None;
    }
    for (prefix, quote) in [(r#"print("[RA3TS] {"#, "\\\""), ("print('[RA3TS] {", "\"")] {
        if line.contains(&format!("{prefix}{quote}kind{quote}:{quote}init{quote}")) {
            return Some(line.replacen(
                prefix,
                &format!("{prefix}{quote}buildId{quote}:{quote}{id}{quote},"),
                1,
            ));
        }
    }
    None
}

#[test]
fn tag_generated_init_print_without_moving_lines() {
    for line in [
        r#"  print("[RA3TS] {\"kind\":\"init\",\"name\":\"RA3TS_INIT_INCOMPLETE\",\"state\":"..s.."}")"#,
        r#"print('[RA3TS] {"kind":"init","name":"RA3TS_INIT_INCOMPLETE","state":'..s..'}')"#,
    ] {
        let tagged = init_print(line, "abc").unwrap();
        assert_eq!(tagged.lines().count(), 1);
        assert!(
            tagged
                .replace('\\', "")
                .contains(r#"[RA3TS] {"buildId":"abc","kind":"init""#)
        );
    }
    assert!(init_print("print(\"RA3TS_INIT_INCOMPLETE\")", "abc").is_none());
}

static LITERAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^"([A-Za-z0-9_.:-]{1,80})""#).unwrap());

pub fn instrument(p: &mut corona::Program, info: &Value) -> Value {
    let id = corona::digest(
        &serde_json::to_vec(&("trace-v1", info, &p.init, &p.frame, &p.locations)).unwrap(),
    );
    let mut sites = 0;
    // Keep the same number of lines, including in frame-only maps with no init.lua.
    for (lua, code) in [("init.lua", &mut p.init), ("frame.lua", &mut p.frame)] {
        let mut out = String::with_capacity(code.len());
        let mut used = false;
        for (n, line) in code.split_inclusive('\n').enumerate() {
            if lua == "frame.lua"
                && let Some(tagged) = init_print(line, &id)
            {
                out.push_str(&tagged);
                continue;
            }
            if let Some(c) = CALL.captures(line) {
                let name = &c[1];
                let kind = if name.starts_with("EventSys.") {
                    "event"
                } else {
                    "action"
                };
                let mut data = json!({"kind":kind,"name":name,"lua":lua,"luaLine":n+1,
                    "data":{"phase":"before"}});
                if (kind == "event" || name == "ExecuteAction")
                    && let Some(arg) = LITERAL.captures(&line[c.get(0).unwrap().end()..])
                {
                    data["data"]["literal"] = json!(&arg[1]);
                }
                // Only compiler-generated ASCII names and numbers enter the literal.
                let suffix = data.to_string();
                out.push_str(&format!(
                    "ra3ts_dbg_trace({}) ",
                    json!(format!(",{}", &suffix[1..]))
                ));
                sites += 1;
                used = true;
            }
            out.push_str(line);
        }
        if used {
            let header = format!(
                concat!(
                    "if not ra3ts_dbg_trace then ra3ts_dbg_total=0 ",
                    "function ra3ts_dbg_trace(s) if ra3ts_dbg_total>={total} then return end ",
                    "local f=GetFrame() if f~=ra3ts_dbg_frame then ra3ts_dbg_frame=f ra3ts_dbg_n=0 end ",
                    "if ra3ts_dbg_n<{per} then ra3ts_dbg_n=ra3ts_dbg_n+1 ra3ts_dbg_total=ra3ts_dbg_total+1 ",
                    r#"local msg="[RA3TS] {{\"buildId\":\"{id}\",\"frame\":"..tostring(f)..s "#,
                    "if exPrintln then exPrintln(msg) else print(msg) end end end end ",
                ),
                total = TOTAL,
                per = PER_FRAME,
                id = id
            );
            *code = header + &out;
        } else {
            *code = out;
        }
    }
    json!({"format":1,"buildId":id,"sites":sites,"perFrame":PER_FRAME,"total":TOTAL})
}

fn trace(line: &str) -> Option<Value> {
    let (_, body) = line.split_once("[RA3TS]")?;
    let v: Value = serde_json::from_str(body.trim()).ok()?;
    // RA3VM wraps stdout in a print record. Unwrap at most one level.
    if v["kind"] == "print"
        && let Some(inner) = v["data"].as_str().and_then(|s| s.strip_prefix("[RA3TS]"))
    {
        let inner: Value = serde_json::from_str(inner.trim()).ok()?;
        return inner.is_object().then_some(inner);
    }
    v.is_object().then_some(v)
}

pub fn lines(input: &str) -> Result<Vec<String>, Value> {
    let input = input.trim_start_matches('\u{feff}');
    if input.trim_start().starts_with(['{', '['])
        && let Ok(mut export) = serde_json::from_str::<Value>(input)
    {
        // RA3VM Trace::query, the JSON-RPC envelope, or the extracted rows.
        if let Some(rows) = export
            .get("rows")
            .or_else(|| export.pointer("/result/rows"))
            .or_else(|| export.is_array().then_some(&export))
        {
            let rows = rows
                .as_array()
                .ok_or_else(|| json!({"code":"DBG003","message":"trace rows 必须是数组"}))?;
            return Ok(rows
                .iter()
                .map(|row| {
                    // Keep offsets without interpreting unrelated VM payloads as logs.
                    if row["kind"] == "print" {
                        row["data"]
                            .as_str()
                            .filter(|s| s.contains("[RA3TS]"))
                            .unwrap_or_default()
                            .to_owned()
                    } else {
                        String::new()
                    }
                })
                .collect());
        }
        if export.get("lines").is_none() && export.get("ok").is_none() {
            return Ok(input.lines().map(str::to_owned).collect());
        }
        let invalid =
            || json!({"code":"DBG003","message":"Lua 日志导出需要 ok=true 和字符串数组 lines"});
        if export["ok"] != true {
            return Err(invalid());
        }
        return serde_json::from_value(export["lines"].take()).map_err(|_| invalid());
    }
    Ok(input.lines().map(str::to_owned).collect())
}

fn identity(record: &Value, expected: &Value) -> &'static str {
    match (record["buildId"].as_str(), expected.as_str()) {
        (Some(id), Some(build)) if !id.trim().is_empty() => {
            if id == build {
                "matched"
            } else {
                "mismatch"
            }
        }
        _ => "unverified",
    }
}

fn incomplete(v: &Value) -> bool {
    v["kind"] == "init" && v["name"] == INIT_INCOMPLETE
}

pub fn mapped_key(line: &str, map: &Value) -> Option<(&'static str, u64)> {
    let v = trace(line)?;
    if identity(&v, &map["buildId"]) != "matched" {
        return None;
    }
    let script = match v["lua"].as_str()? {
        "init.lua" => "init.lua",
        "frame.lua" => "frame.lua",
        _ => return None,
    };
    let pos = v["luaLine"].as_u64()?;
    if incomplete(&v) && (script != "init.lua" || v["state"] != 1 || pos == 0) {
        return None;
    }
    Some((script, pos))
}

fn native(line: &str) -> Option<(&'static str, &'static str, &'static str, &'static str)> {
    let s = line.to_ascii_lowercase();
    if s.contains("team not found") {
        Some((
            "DBG101",
            "引擎报告找不到队伍",
            "可能只传入了玩家名，或队伍不属于当前地图",
            "核对完整的 玩家/队伍 ID、大小写和当前地图快照",
        ))
    } else if s.contains("unexpected null player") {
        Some((
            "DBG102",
            "引擎报告玩家为空",
            "玩家可能未初始化、已退出或标识不匹配",
            "核对触发时机、玩家标识与队伍归属",
        ))
    } else if s.contains("nil global")
        || (s.contains("global ") && (s.contains("nil value") || s.contains("is nil")))
    {
        Some((
            "DBG103",
            "Lua 报告全局值为 nil",
            "可能存在名称拼写、脚本装载顺序或动态依赖问题",
            "核对全局名称、manifest 顺序和依赖裁剪，必要时对照 --full-stdlib",
        ))
    } else {
        None
    }
}

pub fn diagnose(args: &[String], usage: &Value) -> Result<Value, Value> {
    let a = if args.last().is_some_and(|arg| arg == "--json") {
        &args[..args.len() - 1]
    } else {
        args
    };
    let observations = a.last().is_some_and(|arg| arg == "--observations");
    let a = if observations { &a[..a.len() - 1] } else { a };
    let report = match a {
        [_, log] => {
            let input = logs::input(log)?;
            let entries: Vec<_> = lines(&input)?
                .iter()
                .enumerate()
                .map(|(i, raw)| json!({"logLine":i+1,"raw":raw}))
                .collect();
            json!({"entries":entries,"mapped":0,"logSha256":corona::digest(input.as_bytes())})
        }
        [_, _, _] => logs::read(a, usage)?,
        _ => return Err(usage.clone()),
    };
    let mut events = vec![];
    let mut diagnostics = vec![];
    let mut ignored = 0;
    let mut samples = vec![];
    let mut malformed = false;
    for row in report["entries"].as_array().unwrap() {
        let raw = row["raw"].as_str().unwrap();
        let (code, severity, message, hypothesis, suggestion) = if raw.contains("[RA3TS]") {
            if let Some(record) = trace(raw) {
                let state = identity(&record, &report["buildId"]);
                if observations
                    && record["frame"].is_u64()
                    && record["kind"].is_string()
                    && record.get("data").is_some()
                {
                    samples.push(json!({"frame":record["frame"],"kind":record["kind"],"data":record["data"]}));
                }
                let unverified = a.len() == 3
                    && (state != "matched"
                        || (record.get("luaLine").is_some() && row["source"].is_null()));
                events
                    .push(json!({"logLine":row["logLine"],"record":record,"source":row["source"],"buildMatch":state}));
                if incomplete(&record) {
                    let message = match record["state"].as_u64() {
                        Some(0) => "初始化尚未执行，帧逻辑已阻止",
                        Some(1) => {
                            "初始化仍在执行或已中断，帧逻辑已阻止。最后进入的语句不代表异常位置"
                        }
                        _ => "初始化状态未知，请核对原始日志",
                    };
                    diagnostics.push(json!({"code":INIT_INCOMPLETE,"severity":"error","message":message,
                        "evidence":{"logLine":row["logLine"],"raw":raw,"buildMatch":state,
                            "state":record["state"],"lastEntered":row["source"]},
                        "hypothesis":null,"suggestion":"保留并检查此前的首条原始异常，核对初始化脚本的执行顺序和构建身份"}));
                    continue;
                }
                if !unverified {
                    continue;
                }
                (
                    "DBG002",
                    "warning",
                    "结构化位置未匹配当前构建",
                    None,
                    "核对 buildId、Lua 文件名与行号，使用部署时的构建目录",
                )
            } else {
                malformed = true;
                (
                    "DBG001",
                    "warning",
                    "结构化日志缺少有效 JSON 对象",
                    None,
                    "检查 UTF-8、转义和日志是否被截断",
                )
            }
        } else if let Some((code, message, hypothesis, suggestion)) = native(raw) {
            (code, "error", message, Some(hypothesis), suggestion)
        } else {
            ignored += 1;
            continue;
        };
        let mut diagnostic = json!({"code":code,"severity":severity,"message":message,
            "evidence":{"logLine":row["logLine"],"raw":raw,"source":row["source"],
                "buildMatch":trace(raw).map_or("unverified", |v| identity(&v, &report["buildId"]))},
            "hypothesis":hypothesis,"suggestion":suggestion});
        if row["source"].is_object() {
            diagnostic["file"] = row["source"]["file"].clone();
            diagnostic["line"] = row["source"]["line"].clone();
        }
        diagnostics.push(diagnostic);
    }
    let status = if events.iter().any(|e| e["buildMatch"] == "mismatch") {
        "mismatch"
    } else if malformed || events.is_empty() || events.iter().any(|e| e["buildMatch"] != "matched")
    {
        "unverified"
    } else {
        "matched"
    };
    if observations {
        if samples.is_empty() || (a.len() == 3 && status != "matched") {
            return Err(
                json!({"code":"DBG004","message":"没有有效观测或未确认所有事件属于指定构建","buildMatch":status}),
            );
        }
        return Ok(Value::Array(samples));
    }
    Ok(
        json!({"events":events,"diagnostics":diagnostics,"ignored":ignored,
        "buildId":report["buildId"],"buildMatch":status,
        "buildInfoSha256":report["buildInfoSha256"],"logSha256":report["logSha256"],
        "sourceMapSha256":report["sourceMapSha256"]}),
    )
}
