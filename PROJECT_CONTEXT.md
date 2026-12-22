# ra3ts 项目上下文 v1 与实施计划

## 设计决定

超级地编负责解析工程、Mod 继承和地图覆盖，导出同一编辑版本的有效资源。ra3ts 接收不可变快照，检查引用并生成 Lua4。一次 CLI 命令只加载一次，Rust 宿主可以让不同地图各自持有 CompilerSession。编译期间无网络、MCP 或超级地编进程依赖。

用户维护 ra3ts.json。导出器只更新该配置指向的快照，SuperWB 使用 ra3ts/context.json。导出到同目录临时文件，写完后原子替换。保存工程时导出已保存版本，实时检查可传含未保存修改的内存快照。团队可以随源码提交快照，或由 CI 从固定版本的工程和 Mod 生成。保留历史快照才能复现当时的编译环境。

## 快速上手

参考 [示例项目](examples/context/ra3ts.json)、[地图快照](examples/context/context.json)、[入口](examples/context/main.ts) 和 [JSON Schema](schemas/ra3ts.context.schema.json)。示例使用虚构地图和 Mod 数据。使用本仓库构建的 ra3ts，在示例目录运行以下命令。

~~~powershell
ra3ts context validate
ra3ts context info
ra3ts context list waypoints
ra3ts context search things 坦克 --json
ra3ts context describe teams EnemyMain
ra3ts check
ra3ts build
~~~

从仓库根目录也可以显式指定输入。

~~~powershell
ra3ts check --project examples/context/ra3ts.json
ra3ts build examples/context/main.ts out --context examples/context/context.json
~~~

查询默认输出 JSON。search 按 id、symbol、value 和 displayName 做子串匹配，describe 精确匹配 symbol。list 和 search 查询快照内容，不包含标准库回退项。用 ra3ts api 查询内置签名。

## 0.2.1 按需查询物体

先运行 `ra3ts capabilities --json`，检查 contextSchemaVersions 包含 1，features 中 projectContext、mapFacts、checkBuild、dependencies、resourceFacts 均为 true。下面的例子先用无资源事实的地图快照扫描，再切换到同一地图附加查询结果的快照。两个文件仅用于演示，导出器实际更新同一个 context.json。

~~~powershell
ra3ts dependencies examples/resources/main.ts --project examples/context/ra3ts.json --context examples/context/context.json --json
ra3ts check --project examples/resources/ra3ts.json
ra3ts prove --all --project examples/resources/ra3ts.json
~~~

`dependencies [FILE]` 省略入口时使用项目 entry。扫描静态导入图和 MapFacts.hasThing，不执行证明。输出 schemaVersion 为 1，things 是排序去重的物体引擎 ID，references 给出静态引用，unresolved 给出动态来源。位置含 file、line、column，行列从 1 开始。扫描支持常量别名、数组字面量和静态成员，属于保守的源码分析，不能替代 check。动态计算、复杂函数返回值、可变数组或间接调用需另行核对。

[查询快照](examples/resources/context.json) 的 resourceFacts.environmentHash 是有效 Mod 和覆盖内容的稳定标识。resourceFacts.things 只包含入口依赖的 ID。true 表示存在，false 只允许来自完整权威查询，null 或缺键表示未知。查询超时、未加载、数据不完整均不能产生否定结论。不要把全量 Mod 表写入地图。事实存在时，hasThing 严格读取这些结果，未知报 CTX201，明确缺失可证明否定。实际资源参数若明确缺失则报带源码位置的 CTX102，未知报 CTX103 警告。资源事实不能用来证明总数或推断初始归属。省略 resourceFacts 时仍使用原目录规则。

### ra3superwb-cli 多地图工作流

1. 手动打开超级地编并加载目标地图。使用 `ra3superwb-cli --help` 查看当前版本的连接和地图查询命令。桥接仅在线，编辑器未打开直接报错。不得从离线缓存返回结果、启动 headless 实例或自动启动编辑器。
2. 列出已打开的地图，逐一核对工程路径、mapId 和 revision。每次查询、导出和应用都显式选择同一地图，避免根据当前焦点猜测目标。不同地图分别使用各自的 ra3ts.json、快照、基线和输出目录。
3. 对每张地图先导出基础快照，再运行 dependencies。按 things 批量查询该地图的有效资源，把结果附加到 v1 快照。地图版本或资源环境变化时重新扫描查询。未解析引用留给运行时核实。
4. 使用该快照执行 check、prove、build 和 build --check-build。写回前再次核对地图身份、版本和资源环境。ra3ts 可以独立使用已有快照离线编译，离线结果只适用于该历史版本。

## 配置与 Rust 嵌入

显式 `--project` 优先，否则普通独立工程读取当前目录的 `ra3ts.json`，不向父目录搜索。`--context` 覆盖配置里的快照。配置中的 `entry`、`outDir`、`context`、`proof.core` 相对配置文件，命令行显式路径相对工作目录。显式指定的文件缺失或格式错误会终止命令。

当前目录有 `*.ra3msln` 时，自动发现仅使用可见的 `ra3ts/ra3ts.json`（[默认配置](examples/superwb/ra3ts/ra3ts.json)）。在地图根或其 `ra3ts/` 中，编译器在内存中固定 `entry=src/main.ts`、`outDir=compiled`、`context=context.json`，保留校验、证明和其他用户配置，不改写旧模板。无配置时读取已有的 `ra3ts/context.json`。不回退到根配置、根入口、隐藏目录或旧入口，不迁移旧文件。批量证明默认只扫描 `ra3ts/src/`。

新建入口为 `ra3ts/src/main.ts`，输出为 `ra3ts/compiled/`。SuperWB 使用 `ra3ts/superwb.json` 锁定编译器，导出 `ra3ts/context.json`；没有开发脚本时跳过脚本导出。不要复制演示快照。在地图根执行 `ra3ts build --project ra3ts/ra3ts.json`。

配置 schemaVersion 为 1。entry、outDir、context 分别指定入口、输出目录和快照。validation 按目录配置检查策略。可选 proof.strict 为 true 时构建启用 --strict-proof，proof.core 是相对路径数组。check、build、run、verify、coverage 和 prove 共享会话。prove --all 与基线命令在独立工程中未指定目录时使用项目配置所在目录。

`ra3ts --project ra3ts.json --context context.json build [--check-build]` 可显式覆盖入口和输出目录；即使 `ra3ts.json` 省略 `entry`/`outDir`，调用方也可以传入自己的入口与输出目录，同时继续应用配置里的 `validation` 与 `proof`。`build --check-build` 只读比对全部应输出文件（含 `manifest.json`、`build-info.json`、脚本与许可文件）；缺失、过期、被修改或与当前快照/证明/源码不一致时返回结构化错误 `E347`（`path`、`checkBuild: true`），成功时输出包含 `ok`、`current`、`context`、`manifestSha256` 的 JSON。退出码非零时 stderr 是 JSON 诊断，警告行也以 JSON 单独输出。

~~~rust
use corona::context::{CompilerSession, ProjectContext};
fn build(snapshot: serde_json::Value) -> Result<corona::Program, serde_json::Value> {
    let context = ProjectContext::from_json(snapshot)?;
    let session = CompilerSession::new(context);
    session.compile_file("src/main.ts")
}
~~~

也可用 session.compile(source) 编译单段源码。自定义策略在创建会话前调用 context.validation(&policy)。宿主读取 Program.warnings，CLI 将每条警告作为 JSON 写入 stderr。构建产物继续按 manifest.json 数组顺序和原有执行属性部署。

## 快照协议

schemaVersion 固定为 1。snapshot.mapId 是稳定地图 ID，revision 是非负整数版本号，dirty 是可选布尔值。宿主应在每次相关编辑后递增 revision。当前编译器不连接编辑器检查版本新旧。新增描述字段允许保留，改变既有语义需要升级协议。

| 目录 | 代码枚举 | 默认策略 | 资源含义 |
|---|---|---|---|
| things | ThingEnum | warning | Mod 物体类型 |
| waypoints | WaypointEnum | error | 地图路径点 |
| players | PlayerEnum | error | 玩家 |
| teams | TeamEnum | error | 队伍 |

每个目录包含 complete 和 items。每个资源必须给出目录内唯一的稳定 id、合法 ASCII 标识符 symbol 和引擎实际字符串 value，三个字段分别去重。可附 displayName、坐标等元数据（顶层与条目均允许附加字段，编译器忽略不认识的元数据）。队伍可用 ownerId 引用玩家 id，玩家目录完整时检查引用。具名单位可用 thingId、initialTeamId 引用物体类型和队伍，不能确定的归属省略字段而不是写入 false。Schema 校验结构，context validate 还检查唯一性与所属关系。导出器应保持 symbol 稳定，改名时仅修改 value 和显示名；可把来源身份（如 waypointId、objectId、playerIndex、teamIndex、areaId、groupId）写进条目元数据，供再次导出时复用 id/symbol。

- 目录缺省时保持原有行为。
- complete 为 true 时仅使用该目录，即使 items 为空也不会恢复同名内置成员。
- complete 为 false 时未列出的内置成员仍可使用。快照中显式提供的同名符号优先，导出器负责确认覆盖意图。
- 快照静态成员用现有 Lua 字符串编码直接内联，不生成整张资源表。已提供目录禁止动态下标和 for in，避免读到内容不同的 Lua 内置表。

## 诊断边界

未知点号成员始终报告 CTX101 并给出候选。validation 的 off、warning、error 控制字符串检查。完整目录中未收录的字面量在 error 下报 CTX102。部分目录中未收录的字符串仅警告。无法静态确定的变量在开启检查时报告 CTX103 警告，运行时仍需验证。CTX104 表示使用上下文枚举表，CTX105 表示混用资源类别。

检查覆盖显式资源类型的变量、赋值、数组元素及标准库资源参数。类型签名和 [字符串参数标注](stdlib/resources.txt) 共用同一解析规则。用 describe NAME --json 查看 resourceParameters，index 从 0 开始，array 表示允许数组。

## P1 地图事实与形式化证明

[示例入口](examples/context/main.ts) 包含地图前提和数值证明。编译器在词法分析后、证明和 Lua 生成前，将 MapFacts 表达式求值成同一组布尔或整数常量。无需 Lua 运行时表。请保留 MapFacts 作为专用名称。参数写 JSON 风格字符串字面量，匹配目录的实际 value，区分大小写。资源引用关系用稳定 id 存储。

| 语法 | 含义 |
|---|---|
| MapFacts.thingCount、waypointCount、playerCount、teamCount、areaCount、namedUnitCount | 对应完整目录总数，各属性均以 MapFacts. 开头 |
| MapFacts.hasWaypoint("敌军基地-1") | 路径点是否存在。同样支持 hasThing、hasPlayer、hasTeam、hasArea、hasNamedUnit、hasWaypointGroup |
| MapFacts.waypointGroupCount("spawns") | 指定组的路径点数，要求组和路径点目录均完整 |
| MapFacts.teamOwnedBy("Player_2/teamPlayer_2", "Player_2") | 地图定义的队伍所属玩家 |
| MapFacts.initialUnitOnTeam("guard01", "Player_2/teamPlayer_2") | 具名单位的初始队伍 |
| MapFacts.initialUnitType("guard01", "Mod_Tank") | 具名单位的初始物体类型 |

新增 areas、namedUnits 和 waypointGroups 三个事实目录，可通过 context list、search、describe 查询。沿用 id、symbol、value 和 complete，暂不生成新枚举。路径点组必须提供去重的 waypointIds 数组。具名单位可提供 initialTeamId 和 thingId。引用目录完整时，悬空 ID 会使快照校验失败。初始属性只表示开局定义，游戏中所属关系、存活、位置等仍需查询引擎。areas 当前只提供存在性和数量，未计算几何包含关系。任意外部标注不会自动成为求解器假设。

部分目录可确认已列出的资源存在。缺失目录、部分目录中查不到的资源、未记录的关系以及不确定的数量会触发 CTX201，关闭字符串警告也不会改变证明语义。两侧资源都存在且关系已知时才能判断关系真假。用独立 prove 验证地图要求，避免只将要求写成函数调用者的前提。

~~~ts
prove setup() {
    return MapFacts.waypointGroupCount("spawns") > 0;
}

prove spawnBound(i: int)
    requires i >= 0 && i < MapFacts.waypointGroupCount("spawns");
{
    return i < MapFacts.waypointCount;
}
~~~

check 和 prove 的 facts 列出使用的表达式与实际值。Rust 接口见 Program.facts 和 CompilerSession::provenance()。证明只针对当前快照，导出器须保证数据真实性。

### 基线与构建检查

在独立地图工程目录中执行以下流程，首次建立基线后保留 ra3ts.proofs.json。

~~~powershell
ra3ts prove --baseline .
ra3ts prove --diff .
ra3ts prove --locked .
ra3ts build
ra3ts build --check-build
~~~

基线记录解析后的整份快照经 serde_json 紧凑序列化后的 SHA-256，包括 revision、dirty、显示名和数组顺序。文件缩进和对象键顺序无影响。Mod 摘要覆盖 mod、things 和可选 resourceFacts，未读取外部 Mod 文件。变更、增加或移除快照均使 contextChanged 为 true，所有受保护声明列入 impacted。旧版无快照基线继续兼容无快照项目。--diff 重新验证并报告新旧上下文，--locked 拦截变化。审阅通过后显式执行 ra3ts prove --baseline --update .，再运行 --locked。验证失败时不能更新基线。精确到单条证明的依赖追踪留待后续。

构建另写 build-info.json，记录编译器版本、上下文（`snapshot` 的 mapId/revision/dirty 与 sha256）、各源码文件摘要、证明结果、诊断及清单摘要。它不在游戏脚本清单中。--check-build 使用相同构建参数重新编译并逐字节比较本次应输出的文件，不写入、不扫描清单外的旧文件；失败返回 `E347`，检查前应重新导出最新快照。它不会连接运行中的编辑器或代替 prove --locked。超级地编真正应用结果时仍需确认活动地图版本未变化。

超级地编（`RA3CoronaMapTS` 联调工作树）已按本协议实现：导出快照使用原子替换与稳定 id/symbol，调用 `ra3ts build` 后用 `build --check-build` 验证新鲜度，并在导入前核对 `build-info.json` 的 `manifestSha256` 与 `context.snapshot` 版本；证明失败、产物过期或被篡改时不会导入旧产物。完整接入说明见 SuperWB 仓库 `docs/ra3ts-integration.md`。

## 计划与验收

| 阶段 | 状态 | 工作与验收 |
|---|---|---|
| P0 编译器 | 已接入 | 配置、快照、四类目录、Rust 会话、CLI 查询、静态成员内联和诊断。测试覆盖跨地图隔离、中文与转义、目录缺省和不完整、错误引用及查询。 |
| P0 超级地编 | 已联调 | SuperWB 使用单个导出器从真实工程与内存状态导出快照，原子更新上下文并保持稳定 id/symbol；支持可配置的编译器路径和项目入口，实测真实编译并清理旧 Lua 入口、展示结构化诊断。改名后无需改脚本、删除后定位引用、切换 Mod 后刷新物体仍需在真实地图工程中继续回归。 |
| P1 事实和证明 | ra3ts 已接入 | 具名单位、区域、分组、存在性与初始关系。测试覆盖未知事实、反例及不可满足前提；SuperWB 提供物体、路径点、玩家、队伍、区域、具名单位和显式路径点分组，未接管或冲突目录不冒充完整。 |
| P1 可复现构建 | 已联调 | 整份快照摘要、基线重验、变更历史、build-info.json 和只读产物比对；SuperWB 导入前用 `build --check-build` 校验新鲜度并核对 build-info 版本与清单摘要，失败不导入旧产物。称为联调范围仅为超级地编写回地图脚本与校验，不代表游戏实机运行已验收。 |
| P2 编辑体验 | 待开发 | MCP 按需查询与导出，LSP 补全、跳转和引用，必要时派生 .d.ts。大型 Mod 独立缓存，按实际依赖增量重验。 |

## 地图关系与依赖分析

`MapFacts.waypointInGroup("敌军基地-1", "spawns")` 查询指定路径点是否在指定组的显式成员列表里。`MapFacts.initialUnitOwnedBy("guard01", "Player_2")` 沿 initialTeamId 和 ownerId 查询开局归属。参数使用快照 value。缺少对象、分组或归属链时返回 CTX201，不能据此推断否定。两项都可用于 prove，不代表游戏过程中的实时状态。

dependencies 与资源实参检查会合并三元表达式两侧的候选值，包括嵌套分支。扫描不判定分支可达性。动态分支保留 unresolved。可识别先前声明、无参数、返回类型为 string 或 ThingEnum、函数体仅含一条字符串字面量 return 的直接调用。超过解析深度或预算时按未知处理。
