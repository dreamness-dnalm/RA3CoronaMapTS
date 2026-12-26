---
name: ra3ts
description: 编写、迁移、检查和编译 RA3 日冕地图的 ra3ts 脚本。从 SuperWB 超级地编地图工程根目录（*.ra3msln）提出玩法、任务或触发逻辑需求时，即使未提及 ra3ts 也使用此技能。适用于 ra3ts CLI、日冕 Lua4 标准库、地图帧序、prove 契约和 manifest.json 部署问题。普通 TypeScript、Node.js 或其他 Lua 项目不适用。
---

# ra3ts 日冕地图开发

AI 作图必须保证地图至少有 2 个不同玩家的有效出生点。作图前和交付前核对玩家起点路径点（如 Player_1_Start、Player_2_Start），普通路径点和重复玩家不计。缺少时通过地编补齐并复查；无法确认或补齐时报告阻塞，不得宣称可导出。

Agent 编写或修改地图玩法时只用 ra3ts，禁止用原生脚本或手写 Lua 回退或混写。ra3ts 能力不足时停止相关实现并报告阻塞。已有原生脚本和手写 Lua 仅可只读检查。允许编辑地图对象和由编译器生成 Lua。

## 按开发阶段选择资料

先看 `ra3ts capabilities --json`。有 features.agentWorkflow 时用 `ra3ts agent workflow list --json` 选任务，只取 `ra3ts agent workflow show ID --json` 的步骤。模板需替换大写占位符。支持 features.agentSummary 时先读 `ra3ts agent summary --project ra3ts.json --json`，需要详情或旧版支持时用 agent context。unknown 表示缺少事实，unchecked 表示未比对，unverified 表示未验证。

例如 ND-01 新增北侧路线，按 enter、modify、preflight、verify、deliver 选择。保留玩家和未保存编辑，用候选快照检查新增路径点及缺失反例，动态名称待复核。波次异常查 debug。外改后选 recover，在宿主核对旧预览被拒、重新确认和双侧撤销。单独记录实机未测项。

双人顶部按钮、天启、选择菜单与冷却回归见[Agent 自动验收](references/acceptance.md)。先确认可信工具与地图授权；不要把 VM 图标字符串当成贴图存在的证据。
顶部按钮的 desc 直接传中文正文，不要假设会自动解析地图字符串键。模组挂载告警或缺少组件时，未命中的资源只能标记未知。

1. 先确定目标地图、触发条件、玩家范围、帧边界、失败分支和可观察结果。按下节识别工程，执行 `ra3ts --version`、`ra3ts capabilities --json`，再核对无参数 usage。版本锁优先。探测失败时保留错误，按实际支持的命令继续。
2. 查[玩法配方](references/recipes.md)选最接近的独立入口。需要冷却、队伍增援或按钮时直接[导入玩法模块](references/gameplay.md)。涉及多人、事件源、资源或本地化时先读[接入清单](references/integration.md)相应小节。
3. 复杂规则先写[证明与反例](../../VERIFICATION.md)，再接入副作用。按[调试流程](references/debugging.md)核对静态检查、模拟、产物、实机证据。报告已验证范围、未解析资源、待测步骤和回退方法。
   导入离线 Lua 日志时先用 `diagnose DIR LOG --json` 核对 buildMatch，仅 matched 可认定同构建，再用 `--observations` 提取 VM 比对数组。

### 可选 Agent 命令

查 MOD 模板先确认 `ra3ts capabilities --json` 的 `resourceProvider.protocolVersion` 为 1。仅使用 SuperWB 明确交付的当前用户管道或同一 MOD 的按需快照，按[资源查询步骤](references/integration.md#按需查询-mod-模板)获取实际属性。禁止导出全库或凭枚举补值。地图目录仍用 `--resources`，模板快照用 `--mod-snapshot`。未知属性保留未知。

逐项确认本机 usage 列出子命令后再使用，参数和 JSON 开关以该版本帮助为准。缺少能力时按表降级。已支持的命令报错时先排查错误，不跳过失败的检查。

| 需求 | 可探测的命令 | 旧版路径 |
|---|---|---|
| 工程与环境 | `agent context`、`agent inspect` | 读配置、入口、版本锁、context 和已有 manifest |
| 查玩法与接口 | `recipe`、`agent search`、`agent explain` | 查配方索引、api、describe 和 source，缺命令时查离线签名 |
| 资源核对 | `resource` | 查当前地图快照与可选资源目录，列出未知项 |
| 交付检查 | `lint`、`agent validate` | 逐项执行 check、prove、run、build 和支持的产物比对，注明未执行的检查 |

支持新版 CLI 时按[接入清单中的验收步骤](references/integration.md#agent-验收)运行。不要把外部模拟器设成默认执行项。

地编完整地图验收时，Agent 要逐条提取关键需求，生成可执行场景和有意义的业务断言。为断言填写非空 requirementId，用触发前、触发时、下一帧的可观察状态验证结果，补充失败和边界用例。禁止只检查帧数、进程成功或照抄模拟输出。例子中玩家初始资金为 500，第 2 帧只奖励一次 25。

```json
{"frames":3,"requires":{"players":["Player_1"]},"assertions":[
  {"requirementId":"reward-once","frame":1,"path":"/players/Player_1/money","equals":500},
  {"requirementId":"reward-once","frame":2,"path":"/players/Player_1/money","equals":525},
  {"requirementId":"reward-once","frame":3,"path":"/players/Player_1/money","equals":525}
]}
```

用同版候选地图执行 `ra3ts agent verify --project ra3ts.json --map-ir candidate.ir.json --scenario reward.json --strict --json`。requires 的 objects、waypoints、players 仅列初始地图依赖。复核 scenarios[].mapDependencies.needsReview 里的动态引用及运行时创建对象。要求退出码 0、ok=true、顶层和每个场景 worldLoaded=true、verification=passed、逐场景 execution=completed。缺证据、旧 VM、无断言均不能宣称地图验收通过。交付按需求列出场景、断言结果、未覆盖需求及实机待验项。

用户明确授权外部模拟后，先查 `ra3ts capabilities --json` 的 features.bundledVm，再按[离线 VM 指南](../../OFFLINE_VM.md)使用可信同目录工具。核对 simulation.coverage 和 assertions，动态调用、缺失模拟和未执行的断言均须单独报告。工具版本冲突时停止，不从地图配置读取可执行路径。

## 从 SuperWB 地图根开始（写文件前）

1. 在含 `*.ra3msln` 的地图根只使用 `ra3ts/ra3ts.json` 和 `ra3ts/src/main.ts`，版本锁为 `ra3ts/superwb.json`。忽略隐藏目录、根配置和旧入口，不移动、删除或覆盖旧文件。
2. 仅在 `ra3ts/src/` 编写开发脚本。参照[配置示例](../../examples/superwb/ra3ts/ra3ts.json)设置 `entry=src/main.ts`、`outDir=compiled`、`context=context.json`。保留用户配置和证明。快照由 SuperWB 导出，不复制示例。无脚本时跳过脚本导出。
3. 在地图根使用锁定版本执行 `ra3ts check`、`ra3ts prove --all`、`ra3ts build` 和 `ra3ts build --check-build`，核对 `ra3ts/compiled/manifest.json`。下文通用路径示例针对独立项目。

## 0.2.2 验证与日志

用 coverage 区分 requires、ensures 和 invariant。要求显式后置条件时使用 build --strict-ensures，可配合 --core。check 的 runtimeChecks 列出动态实参，apiCalls 提供直接调用的副作用。见 [标注表](../../stdlib/effects.txt)，unknown 不保证纯度。保留与部署对应的构建目录，用 ra3ts locate DIR frame.lua 12 查询源码，用 ra3ts logs DIR game.log 解析已有 UTF-8 日志。不要将 source-map.json 作为地图脚本导入。

## 0.2.1 项目与多地图

先运行 `ra3ts capabilities --json`，按 [上下文协议](../../PROJECT_CONTEXT.md) 检查协议版本与功能。查询实时地图时先手动打开超级地编，按 `ra3superwb-cli --help` 列出地图并明确指定目标 mapId，核对工程路径和 revision。桥接仅在线，编辑器未打开直接报错，无离线缓存、headless 或自动启动回退。每张地图隔离项目配置、快照、基线和输出。已有快照可由 ra3ts 独立离线编译。

用 `ra3ts dependencies --project ra3ts.json --context context.json --json` 扫描入口和导入。只查询 things 中的 ID，核对 unresolved。按当前地图有效资源环境写入 resourceFacts，缺键和 null 不能证明否定，只有完整权威查询才能写 false。用 `ra3ts describe NAME --json` 查 resourceParameters。执行 check、prove、build 和 build --check-build，导入前复核地图版本和环境。参见 [示例](../../examples/resources/main.ts) 与 [快照](../../examples/resources/context.json)。

## 按任务查阅离线资料

只读当前任务相关的小节。遇到不确定的语法先查手册，再用目标版本的编译器验证。随包资料版本见技能目录内的 `references/VERSION`。若与 `ra3ts --version` 不同，以实际编译器的签名和检查结果为准。

- 新写脚本查[语言手册](../../LANGUAGE.md)。迁移 TS 或处理不支持的写法查[语法对照](../../SYNTAX.md)。
- 设计业务规则、检查反例或配置严格构建查[验证指南](../../VERIFICATION.md)和[证明示例](../../examples/proofs.ts)。
- 使用 Unit、Filter、事件和读档查[标准库说明](../../stdlib/README.md)、[过滤器示例](../../examples/filter.ts)和[事件示例](../../examples/events.ts)。诊断报错查[地图模式与诊断](references/patterns.md)。
- 查函数搜[函数签名](../../stdlib/api.txt)，查字段搜[字段类型](../../stdlib/fields.txt)，查资源搜[枚举成员](../../stdlib/enums.txt)。按名称精确搜索，避免整表加载。例如在技能目录执行 `rg "^Unit:is_alive " references/api.txt`。字段每行是字段名和类型，枚举每行是一个完整成员名。原生声明见[引擎签名](../../stdlib/native/engine.d.ts)。
- 示例路径以资料目录为基准。把多文件示例复制到独立目录时保留相对路径。没有编译器时可离线查阅和编写，明确说明尚未运行验证。

## 离线查询实现

先检查无参数 `ra3ts` 的 usage 是否包含 source 和 describe。已发布 v0.1.3 及更早版本请查上面的资料和普通 api 输出。支持新命令时按需执行以下步骤。

1. `ra3ts api UnitHelper --json` 搜索候选，`ra3ts describe UnitHelper.get_unit_from_name --json` 精确查询。读取参数顺序、返回类型、说明与 bounds。引擎返回值范围是验证假设。signatureOverrides 只记录签名修订。
2. 缺少说明或不确定副作用时，用 `ra3ts source UnitHelper.get_unit_from_name` 或 `ra3ts source Unit:is_alive` 阅读实现，按调用关系继续查。类方法在 ra3ts 源码中仍用点号调用。
3. 排查生成代码时用 `ra3ts source Unit:is_alive --lua`。原生 API 只有声明，不推测引擎内部实现。需要跨库检索时用 `ra3ts stdlib --export ./stdlib-inspect` 导出到新目录，避免把导出文件放入地图入口或证明扫描范围。

## 找到入口和工具

- 本机开发环境可从 `$env:LOCALAPPDATA/RA3SuperWB/dev-tools.json` 读取可信的 editor 宿主 exe，按 `Join-Path (Split-Path -Parent $config.editor) 'tools/ra3'` 定位工具。保留宿主版本子目录，逐个核对 exe 和版本。空参打印 usage 只能说明程序可启动。
- 分别保存退出码、stdout 和 stderr，再按命令解析 JSON。负例须核对预期非零码和具体诊断、帧及实际值。stdout 为空时检查 stderr，两路都有内容时不要拼接。原始 JSON 文件用 UTF-8 读取，Python 兼容 BOM 用 `utf-8-sig`。
- 按类别核对快照的 complete。缺项且不完整时记未知。完整表报 CTX102 时核对地图版本、玩家名和角色，重新获取正确快照。仅自建夹具可按题设补角色，保留缺项负例。references 只覆盖已索引的引用，路径点命中不能证明模板合法。
- 无原项目、事件或日志时，分别列出替代输入、可观察结果和原题缺口。布尔退出标志不能验证退出回调，合成日志即使 matched 也只能验证映射，单侧 VM 轨迹无法判断实机偏差。

- 已有地图沿用其资源名、玩家标识和触发时机。新地图可复制 [最小入口](assets/main.ts) 到地图的 `ra3ts/src/main.ts`，只修改副本。
- 用 `ra3ts --version` 确认版本。在解压目录用 `.\ra3ts.exe`，在其他目录用可执行文件绝对路径或 PATH 中的命令。技能单独安装时不含编译器，可从 [GitHub Releases](https://github.com/dreamness-dnalm/RA3CoronaMapTS/releases) 获取。源码仓库中可用 `cargo run --locked -- check <入口>`。
- 先用 `ra3ts api UnitHelper.get_unit_from_name`、`ra3ts api Unit:is_alive` 等查实际签名。结果按名称、返回类型、参数类型排列。冒号表示隐式 self，源码中仍写 `unit.is_alive()`。返回类型 unknown 的接口只能独立调用。不要凭空补游戏 API 或用空实现让检查通过。

## 编写脚本

- 使用 UTF-8 的 .ts 文件、分号和大括号。普通变量必须初始化。函数先声明后调用，写明参数和返回类型。文件开头使用相对路径具名导入。依赖按源码顺序深度优先初始化一次。
- 顶层只运行一次。把需要跨帧保留的状态放在顶层，把每帧逻辑写在 `frame { ... }` 中。一次性动作加状态判断，避免反复创建单位或注册回调。箭头回调按值捕获局部变量，顶层变量在调用时读取。
- RA3 Lua4 中只有 nil 和 false 为假，两者不相等。0 和空字符串为真。`&&` 和 `||` 短路并返回 boolean。判断归零写 `count === 0`，缺省值用 `value ?? fallback`。`0 && true` 为 true，`0 == true` 为 false。
- 普通数组从 0 开始，读取可能返回 nil，写入只允许覆盖或在末尾追加。RichArray 从 1 开始。Record 保留原键。多返回值用 `const [a, b] = f();`，普通调用只取首值。
- 按名查询可能返回 nil。遇到 E212，显式缩窄后再调用方法，如 `const guard = UnitHelper.get_unit_from_name("guard01"); if (guard !== nil) { if (guard.is_alive()) { print(guard.name); } }`。延迟执行时重新查询，分别测存活、销毁和从未存在。同名可复用时还需核对实例身份。
- v0.1.2 支持直接向 ThingEnum 等字符串枚举传入自定义资源名，例如 `UIModule.show_unit_intro("ModTank");`。先查已有成员，未收录时向地图资源表核对字符串。数字枚举和颜色对象仍有类型限制。
- 对象通过标准库工厂取得，先判空。不要手写 tag 或把游戏引擎声明打包为实现。涉及单位、调度和证明时查 [地图模式与诊断](references/patterns.md)。

## 复杂业务先验证规则

先从需求中提取边界、状态转移和失败条件，写 prove 或 model。存在反例时说明冲突，避免为了通过检查擅自放宽规则。再把前提和预期结果写进实际业务函数的 requires 和 ensures，最后接入游戏 API。独立模型不会自动证明实现与模型一致。

先查看无参数 ra3ts 的 usage 判断命令支持情况。v0.1.2 可执行 `ra3ts prove --all .` 汇总各入口，`ra3ts coverage main.ts` 查看具名函数契约覆盖，`ra3ts verify main.ts 5` 联合检查并离线运行。选取实际导入的核心业务目录执行 `ra3ts build main.ts out --strict-proof --core rules`。范围相对工作目录，允许重复 --core。省略范围要求整个入口依赖图都有契约。只有 requires 也会计入覆盖，仍须核对 ensures 是否表达业务需求。已发布 v0.1.1 使用下方基础命令。

## 保留需求和证明

修改已有地图前先读项目中的证明、模型、需求编号与版本库中的 `ra3ts.proofs.json`。有基线且 CLI 支持时，先运行 `ra3ts prove --locked .` 记录原有问题。修改后执行 `ra3ts prove --diff .` 和 `ra3ts prove --locked .`，核对 changes、impacted、errors、反例与需求。没有基线时先做全量证明。在新项目规则稳定后使用 `ra3ts prove --baseline .` 建立基线，纳入 Git。

不得为了通过验证而删除旧证明、收紧前提、放宽保证、减少模型转移或重建基线。与新需求冲突时说明具体编号和反例，请用户确认需求变化。只有明确授权更新基线时才运行 `ra3ts prove --baseline . --update`。使用 `// @requirement ECON-01` 标注需求。版本不支持新命令时保留现有证明，使用 Git 差异和已有验证命令复核。

## 检查、运行与交付

按任务需要执行下列命令。替换示例路径，检查每条命令的退出码。编译地图用 ra3ts，避免让 tsc 改写方言语法。

```powershell
ra3ts check main.ts
ra3ts run main.ts 5
ra3ts build main.ts out
```

1. 检查失败时先读取 stderr 的 JSON，按 file、line、column 定位首个错误，结合 found、message、counterexample 或 trace 修改源文件并重跑。保留有意义的断言与契约。超时或缺少求解器不能计为证明通过。
2. run 的帧数 0 只验证初始化。覆盖事件发生前、当帧和下一帧，必要时增加帧数。离线环境只模拟部分引擎，区分缺少模拟和脚本逻辑失败。不要在多人地图启用会执行聊天内容的 ChatLuaHelper.setup()。
3. build 使用独立输出目录，会覆盖同名文件。capabilities 中 features.clean 为 true 时，默认移除上次清单中的过期脚本，也可用 ra3ts clean --project ra3ts.json 单独清理产物。旧版可能残留脚本。成功后读取 manifest.json，逐项确认路径存在，按清单顺序保留 enabled、runOnce、interval。清单中默认禁用的读档脚本仍须部署。v0.1.2 按需输出标准库，外部 Lua 动态依赖可用 `ra3ts build main.ts out --full-stdlib`。旧版 v0.1.1 默认全量输出，不支持该选项。不要自行排序、合并脚本或额外复制原版 Lua 库。
4. 交付时说明入口、构建目录、清单位置、已运行的检查和仍需实机验证的条件。仅在实际完成时声称已导入地图或完成实机验证。
