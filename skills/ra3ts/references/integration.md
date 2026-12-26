# 地图接入清单

## 按需查询 MOD 模板

从可信 SuperWB 获取当前用户的临时端点并赋给 `$pipe`。仅在 Windows 开发与验证环节连接。先用 search 找候选，再用确切 ID 查询所需字段。例中的 TestTank 是合成测试对象。

```powershell
ra3ts resource info --resource-provider $pipe --json
ra3ts resource schema --resource-provider $pipe --json
ra3ts resource search things Tank --limit 10 --resource-provider $pipe --json
ra3ts resource get TestTank --fields "maxHealth,buildCost,speed,kindOf" --resource-provider $pipe --record-resources used.json --json
ra3ts resource describe TestTank --mod-snapshot used.json --json
ra3ts agent inspect main.ts --mod-snapshot used.json --json
ra3ts agent validate main.ts --bundled-vm --scenario case.json --resource-provider $pipe --record-resources simulation.json --json
```

读取 `exists` 三态。false 表示明确不存在，null 表示未知。只使用 fields 实际返回的键。missingFields、动态 ID、快照未收录均不能推为零或不存在。maxHealth 和 initialHealth 是模板绝对值，不能用实例血量百分比换算。buildTime 用秒，speed 用世界单位每秒，kindOf 是字符串数组。武器伤害、射程、冷却帧和护甲倍率等只在有明确依据时使用，多武器、目标护甲和升级可能影响实战结果。模拟中场景 things 显式值优先。

离线优先用已核实的快照。老工具无协议 v1 时保留原地图目录和枚举查询，标注属性未验证，勿静默切换来源或抓取全量 mod.json。多人验证固定工具版本、modFingerprint、revision、场景及同一份快照。不同机器不得各自实时取值驱动同步逻辑。编辑器切换 MOD 后重新核对及录制。

外部 VM 验收用 `ra3ts agent validate main.ts --bundled-vm --scenario case.json --mod-snapshot simulation.json --strict --json`。实时端点和离线回放均检查 `stages.resourceConsistency`，仅 verified 表示静态阶段与 VM 摘要的指纹和修订都一致。RES202 表示版本变化，查看 simulation.resourceConsistency 的 static、vm 和 changed 后重新录制。RES203 表示证据不足，普通模式警告，严格模式失败。动态 ID 仍由 VM 按需查询。

## Agent 验收

在地图根使用工程选定的编译器，以下 `ra3ts` 代表该可执行文件，不覆盖版本锁。先确认命令可用，入口以工程配置为准：

```powershell
ra3ts agent context --project ra3ts/ra3ts.json --json
ra3ts agent inspect ra3ts/src/main.ts --json
ra3ts lint ra3ts/src/main.ts --strict --json
ra3ts agent validate ra3ts/src/main.ts --frames 5 --json
```

内置模拟只运行指定帧数。需要验证点击、经济或冷却时，先确认外部 RA3VM、Lua 4、地图脚本和场景均可信；外部进程没有沙箱。仅在明确选用外部模拟时，用以下命令替换最后一步，变量为已核实的本地文件路径：

```powershell
ra3ts agent validate ra3ts/src/main.ts --ra3vm $vmExe --scenario $scenarioFile --json
```

分别读取退出码和 stdout/stderr 的 JSON。报告各阶段状态和实际断言数；零断言只说明运行结束。外部模拟退出 3 表示能力未覆盖，不得改成通过。skipped、not_applicable 和 unverified 分开记录。临时构建不能证明已导出地图，另核对 SuperWB 导出版本、清单顺序和实机日志。

## SuperWB MCP 接入

先用 `list_maps` 确认目标地图的 mapRef，再用 `search_operations` 核实当前版本提供的操作与参数。读取用 `run_query`；经授权写入用 `apply_edit`，每次新写入在顶层提供新的 operationId（UUID），重试同一次写入沿用原 ID 和原参数。

1. 实时查资源：`{"mapRef":"<地图引用>","operation":"ra3superwb_resources","arguments":{"kind":"teams","query":"Player_2","limit":20}}`。精确匹配改用 id。检查 source，地图引用不代表当前 MOD 一定有该资源，exists 为 null 表示未知。
2. 地图文本先查 search_strings 和 ra3superwb_validate_strings；确认缺键且允许编辑后用 edit_string 添加，再查重。MOD 文本用资源查询的 strings 类别。
3. 需要同步内存地图时用 edit_ra3ts_snapshot 写入 context.json 和 resources.json，检查 resourcesChanged、resourceCount 和 revision。该操作不保存地图；失败时不要混用两份不同步的快照。
4. 用 run_query 调用 ra3superwb_ra3ts_validate，arguments 为 {}。它只读取磁盘文件，检查锁定版的 ok、exitCode 和 report，不刷新快照、不导出、不启动游戏。版本未锁定、缺失或不支持时单独报告；旧版 check 不能代替完整验收。

## 快照、资源和本地化

从当前地图的 context.json 读取资源事实，保留 revision 和来源。可选的 ra3ts/resources.json 单独存放补充目录，示意如下。

```json
{
  "schemaVersion": 1,
  "resources": [
    {"kind":"things","id":"SovietMiner","displayName":"示例矿车","portrait":"ReplaceTexture","source":"example"},
    {"kind":"waypoints","id":"Entry"}
  ],
  "completeKinds": []
}
```

- 允许 players、teams、waypoints、areas、things、textures、strings、upgrades。按 kind 和 id 联合匹配，保持大小写。仅在同一地图、同一版本且完整列举的类别内，缺项才可判为不存在。目录缺失、局部导出、冲突或过期时列为待核实，重新导出。不要改写 context 或把补充目录塞入 manifest。
- 先核对玩家与队伍归属，再核对物体、生成点、区域和升级。guard 是地图命名单位，另从地图对象核实。示例 Entry、Goal、ReplaceTexture 需要替换。不要把 displayName 当 ID，也不要凭 portrait 推断贴图存在。
- 沿用项目字符串表和键前缀。先确认 UI 参数接收显示文字还是本地化键，沿用现有解析路径。为缺键提供项目约定的回退文本，保留占位符和换行。分别检查中文和另一目标语言的截断、乱码、选项顺序与纹理。翻译不得改变事件编号或分支。

## EventSys 的十一类引擎事件

EventHelper 已移除。初始化先 subscribe，再 take_over_engine_event(type, true)。按需启用事件源，避免重复覆盖引擎回调。以下为 event.source，载荷字段见[标准库](../../../stdlib/README.md)。自定义 emit 不需接管。

| EventSys_EventType | 来源 | 接入检查 |
|---|---|---|
| UNIT_CREATE | 创建对象 ID | UnitModule.register_create_event |
| UNIT_DIE | 死亡对象 ID | UnitHealthModule.register_unit_die_event，攻击者可空 |
| UNIT_TOP_BUTTON_CLICK | 单位 ID | 核对单位与操作玩家 |
| TOP_BUTTON_CLICK | 槽位 | 过滤 1 到 6 格和玩家 |
| DIALOG_CHOICE_CLICK | 对话框 ID | 再检查 btn_index 与玩家 |
| HOT_KEY_PRESS | 命令码 | KeyboardModule.register_hot_key |
| MOUSE_POS | 玩家名 | MouseModule.enable_mouse_pos_event，坐标可能缺失 |
| CUSTOM_BUTTON_CLICK | 按钮序号 | 区分按键状态 |
| CHAT_MESSAGE | 玩家名 | 仅解析允许的指令 |
| UPGRADE_COMPLETE | 升级实例 ID | UpgradeModule.enable_upgrade_complete_event |
| MISSION_HOTSPOT | 热点 ID | EventSys.watch_mission_hotspot，触发后重新监听才会再次触发 |

派发前切换队列，回调中新事件下一帧才处理。同组派发使用监听快照。离开阶段用 unsubscribe 清理订阅，最后一个使用者退出后才释放接管。单位可能已消失，重新查找并判空。读档后检查订阅、冷却和已领奖标志是否重复初始化。

## 多人和反模式

- UI 可见性只控制显示。先核实输入能否在所有客户端同步，再按事件所属玩家、阶段、权限、余额和冷却校验。未确认同步的鼠标、热键、聊天只做本地展示。禁止执行聊天中的 Lua。
- 按玩家隔离冷却与奖励，确定同帧冲突顺序。使用同步帧号和固定遍历顺序，避免本地时间、无序遍历、各端独立随机数决定经济、刷兵或胜负。
- 双端分别测试越权点击、同帧连点、断线与重载。对照相同帧的事件次序、余额、生成数量和终局。单人结算配方不表达多人阵营胜负。
