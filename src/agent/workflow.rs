use super::{Value, json, usage};

// Templates are guidance only. Never execute a workflow during discovery.
fn catalog() -> Vec<Value> {
    vec![
        json!({"id":"enter","when":"进入工程，确认入口与快照",
            "commands":["ra3ts capabilities --json","ra3ts agent summary --project PROJECT --json","ra3ts agent context --project PROJECT --json"],
            "review":"核对入口、地图 ID、修订和未保存编辑。来源未知时先取得同版快照。"}),
        json!({"id":"modify","when":"修改已有玩法或增加模块",
            "commands":["ra3ts agent inspect --project PROJECT --json","ra3ts recipe search TEXT --json","ra3ts recipe show ID --json"],
            "recipes":["area","spawn","waves"],
            "review":"保留玩家、已有导入与帧序。在临时副本修改入口和模块，检查差异。"}),
        json!({"id":"debug","when":"定位日志错误或行为偏差",
            "commands":["ra3ts diagnose DIR LOG --observations --json","ra3ts agent explain CODE --json"],
            "review":"核对日志和构建来源，保留最小复现。版本不匹配时重新采集。"}),
        json!({"id":"preflight","when":"预检候选地图与脚本引用",
            "commands":["ra3ts agent references --project PROJECT --context SNAPSHOT --json","ra3ts resource validate --project PROJECT --context SNAPSHOT --json"],
            "review":"使用同一候选版本的工程与快照。缺失名称按位置修复，动态引用和不完整资源表待复核。"}),
        json!({"id":"verify","when":"检查脚本和离线场景断言",
            "commands":["ra3ts agent validate --project PROJECT --json","ra3ts agent verify --project PROJECT --scenario SCENARIO --json","ra3ts agent verify --project PROJECT --map-ir MAPIR --scenario SCENARIO --strict --json"],
            "example":{"frames":3,"requires":{"players":["Player_1"]},"assertions":[{"requirementId":"reward-once","frame":1,"path":"/players/Player_1/money","equals":500},{"requirementId":"reward-once","frame":2,"path":"/players/Player_1/money","equals":525},{"requirementId":"reward-once","frame":3,"path":"/players/Player_1/money","equals":525}]},
            "review":"仅运行可信场景。按关键需求生成可执行的业务断言，覆盖触发前后和边界，例如第 2 帧仅奖励一次。逐场景确认 worldLoaded=true、verification=passed，复核 mapDependencies.needsReview，报告未覆盖需求和实机待验项。"}),
        json!({"id":"recover","when":"预览过期、验证失败或需要撤销",
            "commands":["ra3ts agent summary --project PROJECT --json","ra3ts agent inspect --project PROJECT --json"],
            "review":"停止写入，保留外部编辑。通过宿主撤销已应用的地图和源码变更，核对两侧差异。重新取快照、预览、验证并确认。"}),
        json!({"id":"deliver","when":"交付构建和验收证据",
            "commands":["ra3ts build --project PROJECT --check-build","ra3ts evidence check DIR --json"],
            "review":"核对已有构建与证据包，归档候选差异、工具版本、断言、未覆盖项和回退方式。"}),
    ]
}

pub(super) fn query(args: &[String]) -> Result<Value, Value> {
    let mut result = match args {
        [op] if op == "list" => {
            let items: Vec<_> = catalog().iter()
                .map(|w| json!({"id":w["id"],"when":w["when"]})).collect();
            Ok(json!({"items":items}))
        }
        [op, id] if op == "show" => catalog().into_iter().find(|w| w["id"] == *id)
            .ok_or_else(|| json!({"code":"AG002","message":"未知工作流","suggestion":"ra3ts agent workflow list --json"})),
        _ => Err(usage()),
    }?;
    result["mapPolicy"] = json!("AI 作图必须保证地图至少有 2 个不同玩家的有效出生点。作图前和交付前核对玩家起点路径点（如 Player_1_Start、Player_2_Start），普通路径点和重复玩家不计。缺少时通过地编补齐并复查；无法确认或补齐时报告阻塞，不得宣称可导出。");
    result["gameplayPolicy"] = json!("Agent 编写或修改地图玩法时只用 ra3ts，禁止用原生脚本或手写 Lua 回退或混写。ra3ts 能力不足时停止相关实现并报告阻塞。已有原生脚本和手写 Lua 仅可只读检查。允许编辑地图对象和由编译器生成 Lua。");
    Ok(result)
}

pub(super) fn summary(c: &Value) -> Value {
    let snapshot = &c["context"]["snapshot"];
    let known = |v: &Value| {
        if v.is_null() {
            json!("unknown")
        } else {
            v.clone()
        }
    };
    json!({
        "version":c["version"], "entry":known(&c["entry"]), "outDir":known(&c["project"]["outDir"]),
        "snapshot":{"mapId":known(&snapshot["mapId"]), "revision":known(&snapshot["revision"]),
            "dirty":known(&snapshot["dirty"]), "sha256":known(&c["context"]["sha256"])},
        "resources":{"count":c["resources"]["count"],"completeKinds":c["resources"]["completeKinds"]},
        "manifest":{"exists":known(&c["manifest"]["exists"]),"current":known(&c["manifest"]["current"])},
        "recipeCount":c["recipeCount"], "runtime":c["runtime"], "validation":"unverified",
        "workflows":"ra3ts agent workflow list --json"
    })
}
