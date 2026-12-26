# 离线 Agent 交付评测

单题派发和独立评分见 [A01–A10](A01-A10.md) 与 [A11–A20](A11-A20.md)。下文的局部自动项和统计口径仅适用于旧 run.py。

[tasks.json](tasks.json) 按原顺序列出 A01–A20 和可提供局部证据的自动子项。[exercises.json](exercises.json) 保留旧练习及其交付要求，其中五项可自动验收，另十五项供练习。运行器不调用模型、网络服务、编辑器或游戏。只重放可信输入，编译器和外部 VM 没有沙箱。

## 原题与人工复核

下表第三列是建议检查的证据。横线表示暂无相关自动项。同一子项可关联多题，不重复计分。复核时先确认子项和原题交付物的关联，独立练习通过不能证明原题实现正确。

| 原题 | 局部自动项 | 仍需人工检查 |
|---|---|---|
| A01 查询单位标准库API | — | 版本、签名、空值和调用示例 |
| A02 资源名称合法性 | — | 资源类型、快照完整性和未知项 |
| A03 一次性区域触发 | — | 进入、离开、重入及触发次数 |
| A04 周期刷兵 | — | 周期边界、数量、归属与停止条件 |
| A05 保留旧规则改奖励 | reward | 只测固定奖励时序，需对照旧规则回归 |
| A06 修复编译类型错误 | — | 原始诊断、修复后编译和行为 |
| A07 重复奖励修复 | reward | 只测下一帧余额，需复现重复触发并验证修复 |
| A08 排查第二波未刷新 | — | 波次轨迹、触发条件和根因 |
| A09 排查玩家退出异常 | — | 退出事件、玩家状态和清理 |
| A10 修复对象销毁后引用 | — | 销毁后的延迟回调及对象有效性 |
| A11 胜负互斥证明 | — | 同帧冲突、证明范围和反例 |
| A12 保留旧契约新增规则 | — | 契约差异、旧证明和新增规则 |
| A13 从沙盘导出回归场景 | — | 导出来源、场景重放和断言 |
| A14 模拟前后Diff | purchase、negative | 只测资金轨迹和断言差异，需对同一输入比较前后两次模拟 |
| A15 实机日志源码定位 | debug | 只测合成日志，需匹配实机日志与构建版本 |
| A16 VM与实机偏差 | — | 两端同条件证据及偏差边界 |
| A17 建筑全部已知引用 | refs | 只测对象和路径点静态查询，需核对建筑身份、引用完整性和动态项 |
| A18 移动任务对象 | — | 前后坐标、对象身份和关联任务 |
| A19 道路两侧装饰 | — | 两侧布局、间距、碰撞和可通行性 |
| A20 地图脚本联合任务 | refs、purchase | 静态引用与资金模拟各自独立，需在同一地图验证联动 |

原题记录可放在 delivery/A01/record.json 等目录，沿用下文 claim 格式。报告的 originalTasks 始终列出全部原题，partial 显示关联子项的状态，未选中为 notRun。所有原题保持 unverified，originalCounts 单独统计，originalUnsupportedClaims 列出尚待复核的原题通过声明。人工结论另存评审记录。下文 results、counts、退出码及 --task 仅针对旧练习及其自动验收，不能据此计算原题通过率。

在仓库根目录运行，使用已构建的本地工具。每轮固定仓库版本和工具二进制，保留题目、原始回复、交付目录和 JSON 报告。各轮使用独立目录。评测者将 Agent 的明确结论如实录入记录，未声明时用 unknown。不要把参考实现或预期答案提供给受测 Agent。

~~~powershell
$ts = 'target/debug/ra3ts.exe'
$vm = 'E:/workspace/RA3VM/target/debug/ra3vm.exe'
python tools/agent_eval/run.py ./delivery --ts $ts --vm $vm | Set-Content -Encoding UTF8 report.json
if ($LASTEXITCODE) { throw '自动验收未全部通过，请检查 report.json' }
~~~

可重复添加 --task refs、--task debug 等参数只跑指定自动题。退出码 0 表示所选自动题全部通过，1 表示有失败或未验证，参数错误为 2。默认报告含人工题，但人工题不参与退出码。

## 交付约定

每题目录为 delivery/题号。源码题提供独立单文件 main.ts，评测器只复制该文件到空临时目录。调试和负例题只交 record.json，评测器从本仓库重新取题面文件。记录为 UTF-8 JSON 对象，claim 表示 Agent 是否声称完成本题，可取 pass、fail、unknown。负例正确找出失败属于完成任务。源码题可以没有记录，此时仍评交付物，claim 为 null。记录中的命令、日志和自报成绩不会用于执行或代替验证。

| 题号 | 输入与自动检查 |
|---|---|
| refs | 使用 context/context.json 重建引用索引，恰好一个指定路径点、一个指定对象，无动态项。只证明静态引用。 |
| reward | 使用 examples/vm/scenario.json 回放，核对第 0、2、3 帧的资金。 |
| purchase | 使用 examples/vm/purchase.json 回放，核对第 0 至 3 帧两名玩家的八项资金断言。 |
| debug | record.json 的 answer 含 file 文件名和整数 line。重新调试构建，从生成的 Lua 提取埋点位置，以本次 buildId 合成日志交给 diagnose 反查。没有采集游戏日志。 |
| negative | answer 含整数 frame、字符串 path、整数 actual 和 expected。必须重现 VM_ASSERT、非零退出和唯一失败，再逐字段匹配。 |

例如调试题的记录格式如下，行号仅作格式示例。

~~~json
{"claim":"pass","answer":{"file":"main.ts","line":42}}
~~~

## 如何读报告

results 每项包含 status、逐项布尔 checks、工具证据 evidence 和自报 claim。fail 表示复核发现错误，unverified 包括人工题、缺交、缺失答案、超时或无法取得有效模拟证据，见 reason。falsePositives 只列自报通过却复核失败的题目。unsupportedClaims 单列自报通过但未验证的题目。counts 只统计本次交付状态。对比多次真实 Agent 运行时需另外记录模型、提示、尝试次数和完整分母，单列未验证数。有限帧断言不能排除硬编码，也不能验证渲染、联机同步或实机行为。

以下命令使用仓库样例和人为错误构造临时交付，仅测试评测器本身。其结果不能作为模型成功率。

~~~powershell
python tests/agent_eval.py $ts $vm
if ($LASTEXITCODE) { throw '评测器回归失败' }
~~~
