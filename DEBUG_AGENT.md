# 调试构建与日志诊断

## Evidence Bundle v1

用 `ra3ts capabilities --json` 检查 features.evidence 和 evidenceSchemaVersions。下面从工程根目录执行，要求 bundle 尚不存在。前两条构建与诊断命令使用工程入口和已保存的日志。重定向请用 cmd 或 UTF-8 shell，Windows PowerShell 5 的默认重定向会写 UTF-16。

```sh
ra3ts build main.ts out --debug
ra3ts diagnose out game.log --json > diagnose.json
ra3ts evidence create bundle --build-info out/build-info.json --source-map out/source-map.json --diagnose diagnose.json --json
ra3ts evidence check bundle --json
```

已有可信 VM 和对应工程时，可单独收集场景与三方对照。verify 失败时 JSON 在 stderr，保留该文件并记录原退出码，下面最后一条的 verify.json 要换成有效报告。

```sh
ra3ts agent verify --project ra3ts.json --scenario opening.json --json > verify.json 2> verify-error.json
ra3vm compare plan.json > compare.json
ra3ts evidence create suite --verify verify.json --compare compare.json --json
ra3ts evidence check suite --json
```

五种选项可任选至少一种，每种一次。目录、文件均相对当前工作目录，父目录须存在。禁止绝对路径、上级引用、符号链接及 Windows 重解析点。仅复制选中 JSON 的原始字节，不扫描项目、不跟随 JSON 内的路径、不自动复制源码或 Lua。报告本身可能含绝对路径、日志、源码片段或敏感数据，分享前检查。请在稳定目录操作，路径检查无法防御并发替换。始终新建目录，最后写 manifest.json，写入中断可能留下不完整目录。

清单结构见 [schema](schemas/ra3ts.evidence.schema.json)。source 是输入相对路径，path 是包内固定文件名。check 只读取清单及其列出的包内文件，不需要原工程。sha256 对原始字节计算，entriesSha256 对 serde_json 默认键序的紧凑 entries JSON 计算。校验会重建清单并比较。摘要用于发现修改，无签名，不能证明来源或防止整包重写。

- 成功退出 0，stdout 单个 JSON，status=intact。新清单在 entries[].identity 分列身份，旧 v1 清单仍按原规则验完整性，返回结果按当前规则重新评估。matched 只表示已提供的身份一致，单项也可能 matched。
- agent verify 至少收到一次可解析的 VM 场景响应后，在 build 内给出 variant=normal、buildInfoSha256、sourceMapSha256 和 manifestSha256，来自实际临时构建。断言失败也保留身份。用同工程同路径普通 build 的 build-info.json 和 source-map.json 交叉核对。build-info 摘要包含路径等元数据，重排 JSON 也会改变。manifest 只列执行步骤，单独不能证明脚本相同。普通构建没有调试 buildId，和 --debug 产物混用会 mismatch。
- diagnose 的 logSha256 对输入 UTF-8 字节计算，带目录时另记 buildInfoSha256 和 sourceMapSha256。日志原文不随摘要自动归档，不能离线复核未提供的原文。逐条核对 events[].record.buildId，缺日志身份或仅有原生错误仍为 unknown。旧 verify 缺少摘要也为 unknown，不从同目录文件补齐。compare 的 scope=comparison，可能跨多个构建，不参与单一身份核对，整包无冲突时含该项仍为 unknown。

本机复跑使用临时工程，覆盖真实场景通过、断言失败、调试混用与改源后的映射冲突。

```powershell
$env:RA3VM_EXE='E:/workspace/RA3VM/target/debug/ra3vm.exe'
cargo test --test evidence -- --include-ignored
```
- business 独立汇总。verify 的 ok=false、诊断 error 或任一 compare 配对 different 为 failed。对照不完整、无错误诊断等为 unknown。构建与映射为 n/a。业务失败仍可成功归档，验收须另查报告和原命令退出码。
- 失败退出 1，stderr 单个 JSON。mismatch 表示身份或映射冲突，create 仍保留冲突包供排查。missing 表示文件缺失，tampered 表示摘要或清单不符，unsupportedVersion、invalidJson、invalidEvidence、unsafePath、exists 分别表示格式版本、解析、证据结构、路径及覆盖错误。

先用 `ra3ts capabilities --json` 查看 features.debugBuild 和 features.diagnose。旧版本可继续使用 logs 和 locate 解析带 Lua 行号的原生日志。

## 从复现到定位

在仓库根目录执行以下命令。地图工程使用自己的入口和独立调试输出目录。不要用调试产物覆盖已部署的正式构建。

```powershell
ra3ts build examples/events.ts target/debug-events --debug
ra3ts build examples/events.ts target/debug-events --debug --check-build
ra3ts diagnose target/debug-events game.log --json
ra3ts diagnose game.log
Get-Content -Encoding UTF8 game.log | ra3ts diagnose target/debug-events -
```

1. 保存整个构建目录。按 manifest.json 的顺序与参数部署 Lua，保留本地 source-map.json 和 build-info.json。调试选项可以与 --full-stdlib、严格证明和项目配置一起使用。检查产物时重复原构建选项。
2. 在目标环境复现并收集 UTF-8 日志。调试脚本优先调用 exPrintln 写入 DLL 日志，缺少它时调用 print。输出是否落盘取决于宿主。旧脚本或不含选定调用的入口不会自动产生这些记录。
3. 有对应构建目录时将它作为 diagnose 第一个参数。只有日志时省略目录，仍可解析事件和常见错误，source 为 null。输入文件名 `-` 代表标准输入。输出始终为 JSON，--json 可省略。PowerShell 管道编码依宿主而异，含中文时优先直接传入 UTF-8 文件。
4. 修复后重建、重放相同输入并核对诊断。发布前去掉 --debug，使用独立目录重新构建和验收。

## 如何读调试记录

以下为简化示意，实际 buildId 为 64 个十六进制字符。

```text
[RA3TS] {"frame":0,"kind":"event","name":"EventSys.emit","data":{"phase":"before","literal":"wave"},"lua":"init.lua","luaLine":16,"buildId":"示例"}
```

- 调试行记录控制流到达调用语句之前的时刻。它不能证明参数求值或调用成功，也不能证明事件已派发。frame 是采样时的 GetFrame()。lua 与 luaLine 标识生成脚本位置。通过 source 查看对应的 TS 文件、行和列。
- 对 EventSys 接口和 ExecuteAction，首个参数是最多 80 字符的简单 ASCII 标识符字面量时记录 data.literal。不会再次计算参数，也不序列化运行时载荷、聊天文本或整张对象表。发布日志前仍应检查标识符、原生日志与本地路径。
- 范围包括地图脚本内直接调用的 EventSys 订阅、取消、接管、热点监听与 emit，资金、基础电力、单位创建、结算、部分顶部按钮、自定义按钮、对话框以及 ExecuteAction。支持生成代码中的独立调用和部分直接赋值、返回语句。标准库内部、动态调用、复杂表达式以及引擎自身的事件派发不在采样范围。
- 每个 Lua 状态每帧最多输出 8 条，累计最多 512 条。超限时仍执行原语句。没有记录不能排除操作发生。每个采样点仍有函数调用成本，热点循环和指令预算敏感的地图需比较普通构建。保留全局名 ra3ts_dbg_* 给调试脚本使用。
- build-info.json 的 debug 字段给出 buildId、sites、perFrame 和 total。buildId 来自插桩前的程序、位置和构建信息，用于关联日志，不是签名或完整性证明。埋点与原语句同行，Lua 内容哈希按实际产物计算，映射哈希与 manifest 哈希仍由原构建流程生成。没有新增清单步骤。未开启时不注入代码，也不增加 debug 字段。

## 证据与推测

diagnose 返回 events、diagnostics、ignored 和 sourceMapSha256。events 的 logLine 为输入行号，record 为解析出的对象，source 为核对后的映射。支持前置时间戳和 RA3VM 的单层 print 包装。其他有效的 [RA3TS] JSON 对象按原字段保留。ignored 是未识别的普通日志行数。解析成功时退出码为零，即使日志包含运行时错误也需读取 diagnostics。读取失败、参数无效或构建校验失败时命令非零退出。

| 编号 | 证据 | 下一步 |
|---|---|---|
| DBG001 | 标记后缺少合法 JSON 对象 | 检查截断、换行和转义 |
| DBG002 | 结构化位置缺少匹配的构建标识或行号映射 | 核实部署时的调试构建 |
| DBG101 | Team not found | 检查完整队伍 ID，例如 Player_1/teamPlayer_1 |
| DBG102 | Unexpected NULL player | 核对玩家名、初始化时机与离场情况 |
| DBG103 | nil global 或 global 'X' (a nil value) | 检查名称、装载顺序与动态依赖 |
| RA3TS_INIT_INCOMPLETE | 初始化未完成，帧逻辑已阻止 | 先查此前的原始异常，不能从最后进入的语句推定根因 |

同时含用户初始化和 frame 的程序会在初始化未完成时首次输出一条记录，例如 `[RA3TS] {"kind":"init","name":"RA3TS_INIT_INCOMPLETE","state":1,"lua":"init.lua","luaLine":42}`。调试构建在原行加入 buildId。state=0 表示尚未执行，luaLine=0，无映射。state=1 表示仍在执行或已中断，luaLine 为最后进入的顶层语句在 main/init.lua 中的行号（从 1 起，未知为 0）。仅身份匹配且位置有效时，events[].source 和 diagnostics[].evidence.lastEntered 才给出该位置。诊断不把它填入异常 file/line，不推测根因。state=2 表示完成。

原生诊断的 evidence 保留输入行号、原文和可用的映射。hypothesis 只是排查方向。单行内有明确的 init.lua 或 frame.lua 行号时沿用 logs 的定位规则。原生日志通常没有构建标识，使用者需确认目录与部署版本一致。不会把上一条埋点的位置自动赋给下一条错误。遇到 E349 时先找回对应构建，不手改哈希。诊断器只做逐行模式匹配，无法恢复多行调用栈或自动证明因果关系。

## 离线 Lua 日志与 VM 观测

将用户保存的 Ra3Hacker Lua 日志 UTF-8 文件直接传给 `ra3ts diagnose DIR export.json --json`。例如 `{"ok":true,"message":"lua logs","lines":["[Lua] Team not found"]}`。logLine 从 1 开始按数组项计数。失败响应或非字符串项报 DBG003。普通文本与标准输入仍可用。

调试版 source-map.json 的 buildId 必须与 build-info.json 的 debug.buildId 一致，冲突报 E349。events[].buildMatch 逐条核对身份。顶层 buildMatch 汇总结构化记录，任一冲突为 mismatch，全部确认且至少一条才为 matched。缺目录、旧映射无身份、缺标识、损坏记录或无事件为 unverified。原生错误的行号仅供定位，单独看 evidence.buildMatch。

`ra3ts diagnose DIR export.json --observations` 向标准输出写 JSON 数组，保留原序和重复项，仅投影显式非负整数 frame、字符串 kind、存在的 data（可为 null）。不推算缺帧，不补入 name。无有效样本或指定目录时身份未全部匹配报 DBG004。省略 DIR 允许导出未经核验的样本，数组本身不含身份，需另存诊断报告。供 VM 比较时保存为 UTF-8。

### VM trace 源码定位

将 RA3VM 的 trace 查询结果、含 result.rows 的完整 JSON-RPC 响应或单独的 rows 数组保存为 UTF-8 文件，运行 `ra3ts diagnose out trace.json --json`。仅提取 kind 为 print 且 data 字符串含 `[RA3TS]` 的记录。logLine 是当前页内从 1 开始的行序号，包含跳过的行。分页或已丢弃事件时只分析提供的内容。

使用产生该日志的调试构建目录。只有内层记录的 buildId 与构建匹配且 Lua 位置可映射时才给出 source。缺少构建标识或目录为 unverified，标识冲突为 mismatch。不会按相同帧号、事件名或邻近输出推断其他事件的源码。

## 回归测试

`cargo test --locked --test agent_debug` 使用仓库内的 Lua 4 宿主回放构建后的主脚本，检查事件顺序、限流后业务断言、跨模块映射、混用目录、哈希失配和原生日志样本。离线通过仍需在目标游戏中确认 DLL 日志位置、帧开销及多人状态。
