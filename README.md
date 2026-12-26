# RA3 Corona Map TS

[超级地编离线工具和 RA3VM 验收](OFFLINE_VM.md) 介绍同目录模拟、工程版本锁和打包校验。

[调试构建与日志定位](DEBUG_AGENT.md)：用独立目录执行 `build --debug`，再用 `diagnose` 对照同一次构建的源码映射。

从 [Agent CLI 指南](AGENT_CLI.md) 查看工程发现、资源查询、规则诊断和 RA3VM 验收命令；从 [ra3ts Skill](skills/ra3ts/SKILL.md) 选择玩法配方和迁移步骤。模拟不验证游戏渲染、实际资源或多人同步。

**点击事件迁移（不兼容变更）**：顶部按钮和对话框不再直接注册回调。用 `EventSys.subscribe(事件类型, handler)` 订阅，再调用 `EventSys.take_over_engine_event(事件类型, true)` 接管。回调签名为 `(event: MapEvent): void`，由每帧运行的 EventSysRunner 派发，无需手动调用 `process_frame()`。

- `TopButtonModule.register_button_click_callback` 和 `EventHelper.register_top_button_click_event` → `EventSys_EventType.TOP_BUTTON_CLICK`，按载荷的 `button_index` 筛选按钮。
- `DialogModule.register_dialog_click_listener` → `EventSys_EventType.DIALOG_CHOICE_CLICK`，读取 `dialog_id` 和 `btn_index`。两种事件均可在判空后用 `TableUtil.get_or_default(payload, "player_name", nil)` 读取玩家名。

[阅读 ra3ts 语言手册](LANGUAGE.md)，按主题学习语法、运行示例并查看与标准 TypeScript 的差异。

**SuperWB 地图工程**：在含 `*.ra3msln` 的地图根使用 [ra3ts/src/main.ts](examples/superwb/ra3ts/src/main.ts) 和 [ra3ts/ra3ts.json](examples/superwb/ra3ts/ra3ts.json)，输出到 `ra3ts/compiled/`。版本锁为 `ra3ts/superwb.json`。详见[项目发现规则](PROJECT_CONTEXT.md)。从编辑器导出真实快照后执行 `ra3ts check`、`ra3ts build`。Windows 包的 `examples/superwb/` 和独立技能包的 `references/examples/superwb/` 只供离线演示，不要把示例快照写入地图。解压后可用 `ra3ts check --project examples/superwb/ra3ts/ra3ts.json` 验包。

ra3ts 是面向日冕地图的静态类型脚本方言。Rust 编译器输出 RA3 Lua 4 源码。离线解释器在 Lua 4.0.1 上实现独立的 boolean 类型，按地图脚本顺序执行标准库、初始化代码和每帧代码。

v0.1.2 提供 [证明优先工作流](VERIFICATION.md)，可用 `ra3ts prove --all examples` 检查全部示例，用 `ra3ts verify examples/proofs.ts 5` 联合检查契约并离线运行。

## 安装和运行

Windows x64 用户可从 [GitHub Releases](https://github.com/dreamness-dnalm/RA3CoronaMapTS/releases) 下载 ZIP，解压后在该目录打开 PowerShell。

```powershell
.\ra3ts.exe --version
.\ra3ts.exe check examples/proofs.ts
.\ra3ts.exe run examples/mission/main.ts 5
```

从源码构建需要 Rust stable、Cargo 和 C 编译器。Windows 可使用 MSVC 和 Windows SDK。无需单独安装 Lua。

```powershell
cargo install --path . --locked
ra3ts check examples/counter.ts
ra3ts run examples/events.ts 5
ra3ts build examples/project/main.ts target/demo
ra3ts api Unit:is_alive
ra3ts run examples/state.ts 1
ra3ts run examples/mission/main.ts 5
ra3ts stdlib
```

`build` 和 `run` 默认只编译入口及其导入文件所需的标准库脚本，包含间接依赖、对应的逐帧任务和读档依赖。裁剪以脚本文件为单位。外部 Lua 或动态脚本可能使用编译器看不到的依赖，可用 `ra3ts build main.ts out --full-stdlib` 保留全部标准库。`ra3ts stdlib` 始终列出完整目录。

标准库的字符串枚举允许直接传入自定义资源名，例如 `UIModule.show_unit_intro("MyModTank");`。已知资源仍推荐 `ThingEnum.SovietMiner`。字符串按原值传给游戏，编译器无法验证资源是否存在。

check 检查类型、执行 prove 并校验 Lua 语法。run 默认执行一帧，指定 0 只做初始化。build 默认更新同名产物并清理过期脚本。按 manifest.json 的数组顺序导入独立脚本，保留文件名、enabled、runOnce 和 interval 配置。RA3 在每层先执行脚本，再按顺序进入子文件夹。导入时保留清单中的目录层级和同级顺序，先放 lib/，再放 main/。库内的 auto_load/ 排在最后。主程序依次执行 main/init.lua（一次）和 main/frame.lua（每帧），空脚本省略。仅导入清单所列文件。

普通顶层具名函数的 Lua 定义在用户初始化语句之前生成。源码仍按声明顺序检查，函数体只在调用时执行。模块初始化、命名空间和类的创建、变量赋值、事件订阅等保持原有执行顺序。

同时生成用户初始化和帧逻辑时，只有初始化正常结束才会执行帧逻辑。Lua 全局 `ra3ts_init_state` 为 nil 表示尚未开始，1 表示正在执行或已经中断，2 表示完成。`ra3ts_init_site` 记录最后进入的顶层初始化语句在 `main/init.lua` 中的起始行（从 1 开始，无位置时报告 0）。若初始化未完成，帧脚本跳过本帧并只打印一次诊断，例如：

```text
[RA3TS] {"kind":"init","name":"RA3TS_INIT_INCOMPLETE","state":1,"lua":"init.lua","luaLine":42}
```

未开始时报告的 state 和 luaLine 均为 0。调试构建还会带上 buildId。请结合首次 Lua 异常排查，顶层行号只表示进入位置，错误可能发生在被调用函数中。帧脚本不会重试初始化。只有帧逻辑的程序无需等待初始化。

### 清理构建产物

- 默认构建先完成编译和校验，再暂存并替换变化的文件。切换全量与按需构建、删除 frame 块或迁移旧版根目录脚本时，会移除上次有效清单中不再需要的脚本。
- `ra3ts clean dist` 清理指定目录的已知产物。`ra3ts clean --project ra3ts.json` 使用项目输出目录。在项目目录也可直接运行 `ra3ts clean`。清理无需重新编译源码。
- `ra3ts build main.ts dist --clean` 强制重新写入全部产物。与只读的 `--check-build` 互斥。后者发现已知路径上的多余脚本时返回 E347。
- 请使用独立输出目录。清单内脚本和构建元数据由编译器管理，手动修改可能被覆盖或删除。清单外的旧库文件仅在与内置库内容一致时清理。其他自定义文件保留。缺少构建记录时不会推断旧文件归属，清单摘要不匹配时停止清理。

## 示例

| 文件 | 演示内容 |
|---|---|
| [counter.ts](examples/counter.ts) | 计数器、布尔证明、每帧更新 |
| [units.ts](examples/units.ts) | Unit 判空、方法调用、FilterBuilder 链式构建 |
| [filter.ts](examples/filter.ts) | 区域过滤、双返回值、数组与遍历 |
| [waves.ts](examples/waves.ts) | 轻量类、只读字段、两个独立实例 |
| [events.ts](examples/events.ts) | 订阅、延迟派发、取消订阅和调度器 |
| [project/main.ts](examples/project/main.ts) | 多文件导入、依赖去重和跨帧状态 |

示例中的 guard 是离线测试单位。真实地图须创建相应单位、计数器和文本资源。离线环境按构建时的依赖规则加载脚本，但 [游戏模拟接口](tools/mock.lua) 只覆盖部分游戏行为。未模拟的函数可能在执行时失败。游戏版本、存档恢复和多人同步仍需要实机验证。

详见 [语法对照表](SYNTAX.md)、[设计文档](DESIGN.md) 和 [迁移说明](stdlib/README.md)。

## 形式化验证（v0.1.2）

[证明示例](examples/proofs.ts) 包含数值命题、函数契约、类不变量、循环归纳和有限状态模型。详见 [验证指南](VERIFICATION.md)。Windows x64 发布包已附带 Z3，解压后请将 z3.exe 与 ra3ts.exe 放在同一目录。数值验证和完整测试套件需要 Z3，运行已编译的地图无需安装求解器。

```powershell
python -m pip install --user z3-solver
cargo run --locked -- check examples/proofs.ts
```

## 开发

```powershell
cargo test --locked
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

仅在更新上游库接口后执行 `python tools/import.py`，需要 Python 3.10 以上。它会重建原生声明、字段、接口、枚举索引和部署顺序。请检查生成的差异。

上游 [Ra3CoronaMapLuaLib 1.5.2](https://github.com/dreamness-dnalm/Ra3CoronaMapLuaLib/tree/e118b1c2b32438023818c71c2f731f26f585112f) 遵循 [MIT 许可](stdlib/LICENSE)。[Lua 4.0.1](https://www.lua.org/ftp/lua-4.0.1.tar.gz) 修改版见 [版权声明](vendor/lua/COPYRIGHT)。

## 证明回归保护（v0.1.4）

在地图目录首次执行 `ra3ts prove --baseline .`，提交生成的 `ra3ts.proofs.json`。修改后用 `ra3ts prove --diff .` 查看变更，构建前用 `ra3ts prove --locked .` 检查。参阅[基线、需求编号、变更历史与模型绑定](VERIFICATION.md)。

## 标准库离线查询（v0.1.4）

```powershell
ra3ts api UnitHelper --json
ra3ts describe UnitHelper
ra3ts describe SchedulerModule.delay_call --json
ra3ts source UnitHelper.get_unit_from_name
ra3ts source Unit:is_alive --lua
ra3ts stdlib --export ./stdlib-inspect
```

普通 `api` 保留文本搜索，`--json` 返回 version 和 items。函数项提供名称、参数类型、返回类型和声明，字段提供类型，枚举列出成员。`describe` 按完整名称查询模块或成员，已注释的接口另有说明。bounds 的数字 target 从 0 开始，result 表示引擎返回值假设。signatureOverrides 是签名修订，不能当成证明。

`source` 输入模块名返回所在文件，输入函数或方法名返回定义。用 `Unit:hunt` 可直接定位扩展文件。`--lua` 查看编译结果，单个片段可能依赖同文件定义及其他模块。游戏原生函数只能查看声明，不能查看引擎实现。

导出会新建目录并写入全部内嵌 ra3ts 脚本、原生声明、签名、执行顺序和许可文件。已有目录会报 E404，避免覆盖。导出副本只供阅读，修改它不会改变编译器。未找到实现时返回 E403。已发布的 v0.1.3 请使用普通 `api` 和 Skill 离线资料。

## Codex 技能

v0.1.3 起，技能包内置语言手册、语法对照、证明指南、标准库索引和示例，可离线查阅。

Windows 发布包内含 `skills/ra3ts`。将整个 `ra3ts` 文件夹复制到 `$CODEX_HOME/skills/`（默认 `~/.codex/skills/`），也可直接将 [ra3ts-skill.zip](https://github.com/dreamness-dnalm/RA3CoronaMapTS/releases/download/v0.2.6/ra3ts-skill.zip) 解压到该目录。确认 `skills/ra3ts/SKILL.md` 存在。

独立技能包不含编译器。将 `ra3ts.exe` 和 `z3.exe` 放在同一目录，将该目录加入 PATH 或在提示中提供路径。新建 Codex 会话后可输入 `$ra3ts 检查 main.ts，离线运行 5 帧并编译到 dist`。

从源码生成离线技能包可用 Python 3.11+ 执行 `python tools/package_skill.py --out target/dist`，将生成的 `ra3ts-skill.zip` 解压到技能目录。仓库内的 `skills/ra3ts` 引用仓库原文，单独复制该源码目录会缺少参考资料。Windows 打包脚本会自动生成同一套离线文档、示例、引擎声明和 API 索引。更改手册时只需维护仓库原文。

## 超级地编项目上下文

见 [项目上下文协议、接入示例和实施计划](PROJECT_CONTEXT.md)。可用 ra3ts check --project examples/context/ra3ts.json 检查示例，使用 ra3ts context info --context examples/context/context.json 查看资源目录。`build --check-build` 只读比对全部产物，缺失、过期或被修改时返回结构化错误 `E347`；成功输出 `ok`、`current`、`context` 和 `manifestSha256`，供超级地编导入前核对版本。


## 0.2.1 资源依赖与证明

用 `ra3ts capabilities --json` 探测协议，`ra3ts dependencies --project examples/context/ra3ts.json --json` 扫描物体依赖。参见 [多地图查询与资源事实](PROJECT_CONTEXT.md)。ra3superwb-cli 仅在线连接已打开的超级地编，未打开直接报错，无缓存、headless 或自动启动回退。ra3ts 可独立编译已有快照。

### 枚举内联与按需保留

默认构建将已知的字符串、数字枚举成员直接写入 Lua。例如 `UnitOutlineTypeEnum.YELLOW` 生成 `"SELECTED"`，`ThingEnum["SovietMiner"]` 生成 `"SovietMiner"`。类型检查仍区分枚举，索引仍保留可空类型。上下文枚举沿用点号访问限制。`ColorEnum` 等对象保留原引用。

动态索引、未知键、遍历和标准库中剩余的运行时引用会保留对应表。对至少 100 个成员的枚举使用动态索引或遍历会提示 `W201`。同一枚举的静态字符串或规范十进制小整数（0 到 65535）支持折叠相等和不等比较。数字 0 仍是数字。外部 Lua 请勿修改枚举或依赖被裁剪的全局表。

查看 `build-info.json` 的 `enumOptimization`。`inlined`、`folded` 分别统计内联与比较折叠次数，`removedTables` 和 `removedTableBytes` 统计省略的枚举声明数量和 Lua 源码字节数，不代表压缩包净减小量。默认统计包含参与链接的标准库模块，使用 `--full-stdlib` 时保留全部标准库声明，仅统计用户代码。

### 构建定位与运行日志

```powershell
ra3ts build examples/events.ts target/trace-demo
ra3ts locate target/trace-demo frame.lua 1
"frame.lua:1: example" | ra3ts logs target/trace-demo -
ra3ts logs target/trace-demo game.log > report.json
```

构建目录内的 `source-map.json` 用于本地排错，不加入游戏清单。保留与部署版本相同的构建目录。映射包含源文件绝对路径，分享报告前注意检查。行号和 UTF-16 列号从 1 开始。映射覆盖用户 init.lua 和 frame.lua，按语句或外层声明定位，含导入模块。标准库与没有来源的辅助代码不提供映射。单行查询无对应项返回 E350。

`logs` 从 UTF-8 文件或标准输入读取现有日志，识别 `frame.lua:12`、`init.lua: line 7` 和 Lua 4 的文件行号格式。输出 entries 保留每行原文、日志行号和源位置，无法定位时 source 为 null。每行最多解析一处。命令校验构建记录、映射与 Lua 的摘要，内容不一致报 E349。`--check-build` 也检查映射文件。旧构建需重新生成。日志本身没有版本标识时，工具无法判断它是否来自所选构建。脚本被改名、拼接或插入额外行后原行号可能失效。命令不注入游戏、不启动模拟器。

### API 副作用和验证

`ra3ts describe Unit:kill --json` 和 `api --json` 的函数条目提供 effects。`check` 和 build-info.json 的验证报告通过 apiCalls 给出静态直接调用位置。分类包括 readState、writeState、ui、enqueueEvent、random。未标注的接口返回 unknown。清单见 [effects.txt](stdlib/effects.txt)，随 stdlib --export 导出。标注描述已知行为，未推断回调、间接调用或传递效果，不参与消除调用或证明纯度。

参见[契约覆盖与动态调用](VERIFICATION.md#契约覆盖与动态调用)和[地图关系与依赖分析](PROJECT_CONTEXT.md#地图关系与依赖分析)。
