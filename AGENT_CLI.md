# ra3ts 地图开发助手

所有示例均使用当前仓库构建的 ra3ts。执行 `cargo build --locked` 后，Windows 可将命令名换成 `.\target\debug\ra3ts.exe`。成功返回 0 和 stdout JSON，失败返回非零和 stderr JSON。加 `--json` 输出紧凑格式。解析方应分别读取两个流，按退出码选择。命令不修改源码、已安装版本或地图构建目录。

## 先选工作流，再读工程

工作流 list 和 show 均在顶层返回 `gameplayPolicy` 和 `mapPolicy`。

AI 作图必须保证地图至少有 2 个不同玩家的有效出生点。作图前和交付前核对玩家起点路径点（如 Player_1_Start、Player_2_Start），普通路径点和重复玩家不计。缺少时通过地编补齐并复查；无法确认或补齐时报告阻塞，不得宣称可导出。

Agent 编写或修改地图玩法时只用 ra3ts，禁止用原生脚本或手写 Lua 回退或混写。ra3ts 能力不足时停止相关实现并报告阻塞。已有原生脚本和手写 Lua 仅可只读检查。允许编辑地图对象和由编译器生成 Lua。

```powershell
ra3ts capabilities --json
ra3ts agent workflow list --json
ra3ts agent workflow show preflight --json
ra3ts agent summary --project ra3ts.json --json
```

检查 features.agentWorkflow 和 features.agentSummary。缺少能力位时按下文使用 agent context 和 recipe。目录不读取工程，即使配置损坏也可查询。list 只列 id 和 when，show 返回 commands、review 和可选的 recipes ID。命令是模板，请替换大写占位符，路径含空格时加引号。PROJECT 为工程配置，SNAPSHOT 为同版地图上下文，DIR 在 diagnose 中指构建目录，在 evidence check 中指证据包。查询不会自动执行步骤。

agent summary [FILE] 复用 context 的入口、配置、快照、资源与 manifest 信息，省略完整配置和资源条目。可用 --project、--context、--resources，实时提供方详情用 agent context 查询。unknown 表示没有该事实，false 和 0 是已知值。资源计数为零时仍须看 completeKinds。manifest.current 为 unchecked 表示尚未比对，validation 和 runtime 为 unverified 表示本次没有验证或实机运行。摘要不能确认磁盘与编辑器同步。

### 按 NORTHERN_DEFENSE.md 选择 ND-01 工作流

1. enter → modify。在临时工程核对玩家、未保存编辑和快照版本。按需 recipe show spawn、area、waves，添加北侧刷新点、路线区域和独立模块，从入口导入。
2. preflight。对候选源码和候选快照检查新增路径点，比较预览前后的正式地图和磁盘源码，要求两者不变。另做缺失名称反例，检查名称与位置，动态名称留待复核。旧快照不能证明候选有效。
3. verify。用可信 VM 场景核对波次断言。失败时选 debug，结合对应版本的日志定位，修复后重新预检。
4. recover。验证后外改相关文件，检查宿主拒绝旧预览，重新预览并确认后检查撤销能恢复地图和源码。预览、冲突拦截和撤销需在宿主联调。
5. deliver。归档候选差异、工具版本、断言和未覆盖项。真实寻路、战斗与多人体验留待实机验收。

## 从工程到玩法

```powershell
ra3ts agent context --project examples/context/ra3ts.json --json
ra3ts agent search 监听 --json
ra3ts agent explain EventSys.subscribe --json
ra3ts agent explain L107 --json
ra3ts describe MoneyModule.add_player_money --json
ra3ts recipe list --json
ra3ts recipe search 波次 --json
ra3ts recipe show events --json
ra3ts agent inspect examples/events.ts --json
ra3ts lint examples/events.ts --strict --json
ra3ts agent validate examples/events.ts --frames 5 --json
```

- `agent context [FILE]` 返回工具版本、工程配置、入口、快照来源、资源摘要和配方数量。配置了 outDir 时也报告已有 manifest 的路径、摘要及步骤数。current 为 unchecked 时请用现有 build --check-build 核实。
- `agent search TEXT` 联查 API、配方和资源。API 签名来自标准库，说明、effects、execution、verification 和 recipes 来自随程序嵌入的 metadata/api.json 与已有副作用表。unknown 不能作为纯函数依据。配方 example 是仓库相对路径。修改 recipes/*.json 或元数据后需重新构建。
- `agent inspect [FILE]` 读取入口及导入模块，给出 sources、references、report.apiCalls、覆盖率和诊断。编译阶段已经执行显式证明。inspect 不执行地图。
- 工程发现与原有 CLI 一致，可在工程工作目录运行或显式指定 `--project FILE`，也可覆盖 `--context FILE`。省略入口时读取工程 entry。配方和 explain 可脱离工程运行。

## 地图引用索引

`ra3ts agent references main.ts --context context.json --json` 读取入口及静态导入，也可用 `--project FILE` 提供入口和上下文。能力位为 `features.agentReferences`。返回示例

```json
{"references":[{"kind":"waypoint","name":"敌军基地-1","file":"main.ts","line":2,"column":29}],"dynamic":[{"kind":"object","name":null,"file":"main.ts","line":5,"column":22}]}
```

地图端按 `kind + name` 查全部使用点，脚本端按文件和参数起始行列反查地图名称。行列从 1 开始，列按 UTF-16 计数。类型为 `object`（脚本名）、`waypoint`（路径点）或 `area`（区域）。枚举取上下文的 value。索引覆盖已识别的宿主调用参数，如 UnitModule.from_name、WaypointModule.get_position、AreaModule.is_unit_in_area。普通字符串、创建时命名及任意 ExecuteAction 参数不作名称查找。静态名称不保证对象存在或调用已执行。变量、条件选择等无法唯一确定的名称只进 dynamic，不能据此跳转到具体对象。

## 资源目录和类型

### SuperWB 按需查询

先看 `ra3ts capabilities --json` 与 `ra3vm support --json` 顶层 `resourceProvider.protocolVersion` 是否为 1。实时 MOD 数据唯一来源为显式 `--resource-provider pipe://NAME`，端点由可信 SuperWB 创建并限制到当前 Windows 用户。CLI 只接受本机管道名，不扫描端点，不经 serve 标准输入输出，不加载全量 mod.json。离线传 `--mod-snapshot FILE`，与管道互斥。无参数时沿用原目录逻辑，get 是 describe 的别名。资源查询时不可混入地图目录参数 `--resources FILE`。agent 可同时用地图目录和 MOD 事实。

```powershell
ra3ts resource info --resource-provider $pipe --json
ra3ts resource schema --resource-provider $pipe --json
ra3ts resource search GameObject Test --offset 0 --limit 10 --resource-provider $pipe --json
ra3ts resource get TestTank --fields "maxHealth,initialHealth,kindOf,speed" --resource-provider $pipe --record-resources used.json --json
ra3ts resource describe things TestTank --mod-snapshot used.json --json
ra3ts agent context main.ts --resource-provider $pipe --json
ra3ts agent inspect main.ts --resources resources.json --mod-snapshot used.json --json
ra3ts agent validate main.ts --ra3vm $vm --scenario case.json --resource-provider $pipe --record-resources runtime.json --json
ra3ts run main.ts --engine ra3vm --scenario case.json --mod-snapshot runtime.json
```

每次命令使用一个持久连接，按 UTF-8 无 BOM、LF 分隔的 JSON-RPC 2.0 数字 ID 收发。open 绑定会话，后续携带 sessionId，正常结束 close。单次 CLI 查询总超时 10 秒，单行及 CLI 快照各限 4 MiB。服务失效 -32001、断线、格式错误或超时中止并报告 RES201，核对版本后显式重试。search 要求非空关键词，每页默认 20，最多 100。离线只搜快照中已确认存在的 ID 或已有 displayName。get/describe 精确查询，结果兼有 items 和单项字段。exists 为 true、false、null 分别表示存在、不存在、未知。缺键列入 missingFields，快照外 ID 仍未知。详见[属性和多人约束](skills/ra3ts/references/integration.md#按需查询-mod-模板)。

未指定 --fields 时请求 v1 的 instanceId、maxHealth、initialHealth、kindOf、buildCost、buildTime、speed、portrait、displayName、energyProduction、weaponDamage、weaponRange、weaponCooldownFrames、armorMultiplier。schema 列出协议词汇，不保证模板具备每个属性。只将有来源的数值视作事实。静态武器和护甲数据无法证明完整战斗结果，需另做实机验证。

agent context、inspect、validate 只批量查询编译器识别出的静态 things 引用，去重后每批最多 64 项。结果见 context 的 modResources，明确缺失在 inspect/validate 产生 RES101，动态引用保留诊断。原项目类型、完整目录和编译错误仍有效。内置模拟不消费模板属性。外部模拟单独建立会话，run 和 validate 将 --mod-snapshot 映射到 RA3VM 的 --resources，直接传递 --resource-provider 和 --record-resources。旧 VM 缺少协议时显式报错，需升级或移除这些参数并标记未验证。

录制必须指定实时端点及新文件。快照只含 schemaVersion、modFingerprint、revision 和本次查询的 items。外部模拟由 VM 独占录制运行时用到的模板，可能与静态引用集不同。静态与运行时查询间请保持编辑器环境稳定，分别核对指纹和修订。要求固定输入时，所有人使用同一快照回放，不依赖实时会话。

### 跨阶段资源一致性

```powershell
ra3ts agent validate main.ts --bundled-vm --scenario case.json --resource-provider $pipe --record-resources used-runtime.json --strict --json
ra3ts agent validate main.ts --bundled-vm --scenario case.json --mod-snapshot used-runtime.json --strict --json
```

显式选择资源源与外部 VM 后，validate 逐字比较静态阶段的 modFingerprint、revision 和 VM 末行 summary.resourceProvider 中的同名字符串。实时模式允许 VM 继续查询动态 ID。离线模式同样以 VM 实际返回的版本为据。无需增加额外管道请求或录制文件。查看 `stages.resourceConsistency` 和 `simulation.resourceConsistency` 下的 static、vm 两份证据。

- `verified` 表示两个字段都存在且一致。它不保证静态和运行时查询过相同的 ID，也不保证所有属性已知。
- `mismatch` 表示至少一个已知字段不同，RES202 列出 changed 键，命令失败。即使另一个字段缺失或模拟断言通过也不能接受该结果。
- `unverified` 表示未取得完整证据。旧版 v1 摘要缺字段、值为空或类型错误时，RES203 默认警告，模拟不会显示 passed。为兼容旧工具，普通模式仅有该警告时仍可返回零，自动验收请用 --strict 或要求上述状态为 verified。未指定资源源的外部模拟及内置模拟沿用原流程。

### 可复现联调

仅使用可信合成服务和内嵌 Lua 的配套测试 VM。先在 ra3ts 根运行下列命令。最后一行的三个路径指向各自已构建的可执行文件，脚本在临时目录按发行布局复制工具并自动关闭样例服务，验证显式 VM、同目录 VM、停服回放和场景覆盖。

```powershell
cargo test --locked --offline --test resource_provider
python tests/provider_vm.py target/debug/ra3ts.exe $vm $resourceHost
```

单独测编辑器时，在 SuperWB 工作树运行 `dotnet run --no-build --project tests/ResourceHost -- --fixture`，将首行端点赋给 ra3ts 终端的 `$env:SUPERWB_TEST_PIPE`，执行 `cargo test --locked --offline --test resource_provider superwb_fixture -- --ignored`，完成后关闭测试服务。断言包括 TestTank 的 500 生命、800 成本、60 速度、VEHICLE 分类，TestUnknown 存在但无字段，MissingTank 明确不存在。

### 地图目录

```powershell
ra3ts resource list teams --project examples/context/ra3ts.json --json
ra3ts resource search things Tank --json
ra3ts resource describe things CustomTank --project examples/context/ra3ts.json --json
ra3ts resource validate examples/recipes/spawn.ts --json
ra3ts resource validate ra3ts/resources.json --json
```

list 可省略类别，search 和 describe 可省略开头的类别。validate 可直接检查 JSON，传 TS 则检查编译器解析出的实际引用。若既无入口也无工程，只返回目录校验结果。支持 `--resources FILE`。自动发现依次查找 context 同目录、工程目录、入口目录、src 的父目录及当前目录下 ra3ts/resources.json，采用首个已有文件。格式见 [JSON Schema](schemas/ra3ts.resources.schema.json)。

```json
{
  "schemaVersion": 1,
  "resources": [
    {"kind": "waypoints", "id": "Entry", "displayName": "增援入口"},
    {"kind": "things", "id": "SovietMiner", "source": "export"}
  ],
  "completeKinds": ["waypoints"]
}
```

id 使用脚本传给引擎的值。context.json 仍负责提供枚举符号、地图事实及验证策略。独立目录提供存在性证据，不能扩充编译器的枚举声明。目录支持 players、teams、waypoints、areas、things、textures、strings、upgrades。同一类别 id 必须唯一。标准库候选标记 availability 为 unknown。只有完整类别缺项或明确否定事实能判定不存在。目录不全、动态值或不可解析值报告 RES103，保持警告。RES101 表示完整目录缺项，RES102 表示类型不符。编译器也可能先报 E203、CTX 系列诊断。请用 describe 核对 resourceParameters 的零基参数位置，核实名称后手动修复。

## 诊断与阶段结果

诊断包含 code、severity、message、suggestion，能定位时附 file、line 和 column。不会自动改名、删除调用或更改事件接管。lint 默认警告不阻断，`--strict` 使 lint 警告阻断，资源未知仍按未知处理。可用 `agent explain CODE` 查主要规则。

| 编号 | 检查 |
| --- | --- |
| L101 / L102 | 重复注册或调度、手动派发事件 |
| L103 / L104 | 高频修改游戏状态、重复刷新界面 |
| L105 / L106 | 高频随机调用、循环投递事件 |
| L107 / L108 | 未发现对应引擎事件接管、回调直接回发同名事件 |

调用上下文区分初始化、frame、普通函数和箭头回调。分析沿 frame 无条件直接调用传播，也检查循环内调用。分支、间接引用、动态事件名和回调实际频率仍需人工检查。静态规则不能证明多人同步或玩法正确。

`agent validate [FILE]` 返回 ok、stages、diagnostics 和可用证据。check、resources、lint、proof、simulation、build、runtime 各自报告结果。未执行为 skipped，没有证明义务为 not_applicable。内置模拟默认一帧，`--frames 0` 只做初始化。构建复用正式链接、清单、源码映射和摘要生成逻辑，在内存完成。遵循工程 proof.strict 和 proof.core。独立构建成功不能抵消模拟失败。runtime 始终为 unverified，需另行实机验收。

## 显式接入 RA3VM

**仅运行可信程序、脚本和场景。外部 Lua 4 进程具有本机文件与进程权限，没有沙箱。** 默认不启动外部程序。必须同时指定两个文件路径，帧数由场景决定，不能同时传 --frames。

```powershell
ra3ts agent validate E:/workspace/RA3VM/examples/acceptance.ts --ra3vm E:/workspace/RA3VM/target/debug/ra3vm.exe --scenario E:/workspace/RA3VM/examples/acceptance.json --json
```

外部模式替代内置模拟。CLI 将本次产物写入新建临时目录，调用 `ra3vm simulate <manifest.json> <scenario.json>`，结束后清理该目录。RA3VM 需要可用的 lua4 或 RA3VM_LUA4。每行 [RA3TS] 后的 JSON 对象保留在 simulation.events，diagnostic 同时进入顶层诊断。simulation.exitCode 保留子进程退出码。仅退出 0 且末行 summary.passed 为 true 算模拟通过。1 表示断言或 Lua 错误，2 表示输入或环境错误，3 标记 unsupported 并使综合验证失败。没有场景断言时通过只表示运行结束。

常规测试使用 `cargo test --locked`。在有可信 RA3VM 调试构建及 Lua 4 的环境，设置 `$env:RA3VM_ROOT='E:/workspace/RA3VM'` 后执行 `cargo test --locked --test agent -- --include-ignored`，覆盖成功和失败场景。

同目录 VM、离线打包及锁定版本见[离线工具指南](OFFLINE_VM.md)。外部验证还会核对能力表、场景断言事件和末帧。仅有成功摘要不足以证明断言执行。


## 项目场景联合验证

地编完整地图验收使用同版候选 MapIR，先按关键需求编写可执行断言。以 `examples/vm/main.ts` 为例，需求是第 2 帧给 Player_1 奖励 25 且只发一次。把下面场景存为 reward.json。

```json
{"frames":3,"requires":{"players":["Player_1"]},"assertions":[
  {"requirementId":"reward-once","frame":1,"path":"/players/Player_1/money","equals":500},
  {"requirementId":"reward-once","frame":2,"path":"/players/Player_1/money","equals":525},
  {"requirementId":"reward-once","frame":3,"path":"/players/Player_1/money","equals":525}
]}
```

```powershell
ra3ts agent verify --project ra3ts.json --map-ir candidate.ir.json --scenario reward.json --strict --json
```

编译器读取 MapIR v1，在临时场景中用它覆盖顶层 mapWorld 并清空 scripts，只运行本次构建。原文件保持不变，报告保留输入场景路径。可选 requires.objects、waypoints、players 分别列出必须在地图初始状态存在的名称，区分大小写。编译器也用 agent references 的结果检查静态路径点和区域。动态名称和初始地图缺失的对象列入 scenarios[].mapDependencies.needsReview，逐项确认是否在运行时创建。

地图模式每个场景至少有一条标注非空 requirementId 的断言。按需求核对 requirementIds、事件、帧和期望值，报告未覆盖需求。检查退出码为 0、ok=true、顶层及逐场景 worldLoaded=true 和 verification=passed、各场景 execution=completed。旧 VM 缺证据时拒绝地图验收。仅有 passed 或无断言的冒烟测试无法证明业务正确。离线通过仍需实机核对渲染、同步与引擎行为。

独立场景沿用原命令。

```powershell
ra3ts agent verify --project ra3ts.json --scenario opening.json --scenario victory.json --strict --json
```

项目提供入口。至少指定一个场景，路径相对当前工作目录。默认使用编译器同目录的 RA3VM，也可传 `--ra3vm EXE` 指定可信程序。外部进程没有沙箱。每个场景自行指定帧数，不能传 `--frames`。可沿用 validate 的资源源参数，多场景不接受 `--record-resources`，以免覆盖同一份录制。

命令复用 validate 的编译、项目证明策略和 lint，一次构建后按参数顺序在独立临时目录运行场景，不写项目 outDir。单个场景失败仍继续运行其余场景。编译或证明阻断构建时，查看 `stages` 和 `diagnostics`，模拟为 skipped。未配置证明时 proof 可能为 not_applicable。要强制核心函数契约覆盖，请配置项目 proof.strict 和 proof.core。

- `stages.proof`、`stages.build`、`stages.simulation` 给出各阶段结果，`build.manifestSha256` 标识本次构建。实机状态 runtime 仍为 unverified。
- `scenarios` 保存逐场景路径、退出码、事件、断言和覆盖证据。运行前出错时只保留路径和失败状态。场景诊断包含从 0 开始的 scenarioIndex 和输入路径 scenario。
- `simulation.total` 和 `simulation.passed` 统计场景数。`simulation.assertions.requested` 汇总可读取报告中的断言数，passed 仅计入整组断言得到验证的场景。`simulation.coverage` 合并去重 known、unknown、dynamic，范围限于 main/*.lua 的直接原生调用。顶层 coverage 仍表示函数契约覆盖。
- 严格模式要求每个场景至少有一条断言（AG005），能力表不可用时也拒绝通过（AG006）。断言按帧、路径、期望值逐条核对事件和最终摘要。非严格模式允许无断言的冒烟测试，其 assertions.status 为 none。请同时检查退出码和 ok，失败 JSON 写入标准错误。
