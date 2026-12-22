---
name: ra3ts
description: 编写、迁移、检查和编译 RA3 日冕地图的 ra3ts 脚本。从 SuperWB 超级地编地图工程根目录（*.ra3msln）提出玩法、任务或触发逻辑需求时，即使未提及 ra3ts 也使用此技能。适用于 ra3ts CLI、日冕 Lua4 标准库、地图帧序、prove 契约和 manifest.json 部署问题。普通 TypeScript、Node.js 或其他 Lua 项目不适用。
---

# ra3ts 日冕地图开发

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

- 已有地图沿用其资源名、玩家标识和触发时机。新地图可复制 [最小入口](assets/main.ts) 到地图的 `ra3ts/src/main.ts`，只修改副本。
- 用 `ra3ts --version` 确认版本。在解压目录用 `.\ra3ts.exe`，在其他目录用可执行文件绝对路径或 PATH 中的命令。技能单独安装时不含编译器，可从 [GitHub Releases](https://github.com/dreamness-dnalm/RA3CoronaMapTS/releases) 获取。源码仓库中可用 `cargo run --locked -- check <入口>`。
- 先用 `ra3ts api UnitHelper.get_unit_from_name`、`ra3ts api Unit:is_alive` 等查实际签名。结果按名称、返回类型、参数类型排列。冒号表示隐式 self，源码中仍写 `unit.is_alive()`。返回类型 unknown 的接口只能独立调用。不要凭空补游戏 API 或用空实现让检查通过。

## 编写脚本

- 使用 UTF-8 的 .ts 文件、分号和大括号。普通变量必须初始化。函数先声明后调用，写明参数和返回类型。文件开头使用相对路径具名导入。依赖按源码顺序深度优先初始化一次。
- 顶层只运行一次。把需要跨帧保留的状态放在顶层，把每帧逻辑写在 `frame { ... }` 中。一次性动作加状态判断，避免反复创建单位或注册回调。箭头回调按值捕获局部变量，顶层变量在调用时读取。
- RA3 Lua4 中只有 nil 和 false 为假，两者不相等。0 和空字符串为真。`&&` 和 `||` 短路并返回 boolean。判断归零写 `count === 0`，缺省值用 `value ?? fallback`。`0 && true` 为 true，`0 == true` 为 false。
- 普通数组从 0 开始，读取可能返回 nil，写入只允许覆盖或在末尾追加。RichArray 从 1 开始。Record 保留原键。多返回值用 `const [a, b] = f();`，普通调用只取首值。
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
