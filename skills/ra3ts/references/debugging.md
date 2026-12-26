# 从诊断回到地图

遇到 RA3TS_INIT_INCOMPLETE 时先保留此前首条原始错误。含用户初始化和 frame 的程序在初始化未完成时阻止帧逻辑并首次报告。state=0 为未执行，无位置。state=1 为执行中或中断，仅匹配调试构建的 evidence.lastEntered 可定位最后进入的顶层语句，不能据此断定异常行或根因。state=2 为完成。不要自动重试初始化。

## 离线证据包

确认 capabilities 中 features.evidence 且 evidenceSchemaVersions 包含 1。在工程根目录显式选择 UTF-8 JSON，使用未占用的相对目录。只打包允许分享的报告，先检查里面的日志和路径。

```sh
ra3ts evidence create bundle --build-info out/build-info.json --source-map out/source-map.json --diagnose diagnose.json --verify verify.json --compare compare.json --json
ra3ts evidence check bundle --json
```

缺哪项就省略对应选项，至少保留一项。check 不访问原工程。报告时分开列出 status、buildMatch、business。退出 0 仅表示完整性检查通过，unknown 不证明同源，failed 仍须排查。退出 1 读取 stderr，区分 missing、tampered 和 mismatch，冲突包会保留。不要改写报告补 buildId，也不要把摘要当作签名。

先核对 `capabilities --json` 中的 features.debugBuild 和 features.diagnose。若工程允许命令行构建且支持调试，使用独立输出目录，不覆盖已部署产物：

```powershell
ra3ts build ra3ts/src/main.ts target/debug-map --debug
ra3ts build ra3ts/src/main.ts target/debug-map --debug --check-build
ra3ts diagnose target/debug-map game.log --json
ra3ts diagnose target/debug-map export.json --json
ra3ts diagnose target/debug-map export.json --observations
```

若 features.offlineLuaLogs 和 features.observations 可用，可直接读取用户离线保存的 Ra3Hacker Lua 日志（ok 为 true，lines 为字符串数组）。仅在 buildMatch 为 matched 时将观测数组用于同构建比对。mismatch 表示冲突，unverified 表示无法确认。逐条核对 events 与原生 diagnostics 的 evidence，原生行号不能证明版本。观测只保留明确非负整数 frame、字符串 kind 和 data，按输入顺序输出。无目录导出没有身份保证。

只配对同次构建和日志。埋点标记调用前位置，不证明执行成功；每帧最多 8 条、累计最多 512 条，缺失记录不表示未执行。结合状态读回与断言判断效果。旧版使用 logs、locate，并保留原始日志。

1. 记录编译器版本、工程、快照 revision、命令、退出码和首条诊断。保留 code、severity、message 以及可选 file、line、suggestion。旧版缺字段时附原始 stderr。查[错误码](patterns.md)，先修源文件再重跑。
2. 对边界写可失败断言。以冷却为例，检查首次成功、到期前一帧拒绝、到期当帧成功、同帧第二次拒绝。证明应覆盖实际状态转移，核对 requires 是否排除了合法请求，ensures 是否约束成功和拒绝两条路径。保留反例、旧基线和需求编号。求解器不可用时明确标注未证明。
3. 用 run 分离初始化与逐帧错误。先跑 0 帧，再覆盖触发前、当帧和下一帧。对 E501/E502 检查 stage 和[模拟范围](gameplay.md)。旧版可能缺少区域和 UI 接口。遇缺口保留失败记录，提取纯规则单测，并把区域、按钮、对话框列入实机复测。
4. 在独立输出目录 build，核对 manifest.json 的路径、顺序和启用参数。部署前保存上一套对应的脚本、清单和映射。失败时按原清单恢复整套，避免混用版本。保留 source-map.json 供定位。
5. 收集运行日志时每行使用 `[RA3TS] {"frame":30,"kind":"reward","name":"payday","data":{"amount":100}}`。这是日志格式示意，需由实际接入方输出。按帧和名称比对预期，缺记录不能证明事件未发生。支持时用 `ra3ts logs DIR game.log` 和 `ra3ts locate DIR frame.lua 12` 解析同一构建，映射缺失时保留原 Lua 位置。
6. 交付时分列编译、证明、离线模拟、地图导入、实机和双端结果。未执行的步骤附触发方法与预期，例如第 900 帧同时到达和超时时只能出现一次胜利画面。
