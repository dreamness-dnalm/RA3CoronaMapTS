# 独立试跑 d8de

按上级 tasks.json 顺序评测。原始工作树 HEAD e9b2d9ace37996bdfd8a09044d646d4534f789f2，已有未提交改动。全部题使用宿主旁安装版 ra3ts 0.2.5、ra3vm 0.1.0，精确 SHA256 在 evidence.json 的 ra3ts、ra3vm。各题证据键以题号开头。source 为可单独保存成 main.ts 的源码，scenario 为对应输入，output 留存判定需要的断言、诊断、摘要或工具响应，roster 为帧末单位名。临时路径和 buildId 可能变化。无实机、真实地图或用户会话数据。

在仓库根运行，脚本会更新本目录生成的证据与五项练习交付物。需要 Python、配套 Z3 和本机 Lua4 环境。仅启动独立临时进程，A13 使用新建 VM 的标准输入输出。负例预期退出 1，其他工具预期 0，长命令和真实退出码见 argv、exit、expected。

~~~powershell
$config = Get-Content "$env:LOCALAPPDATA/RA3SuperWB/dev-tools.json" -Raw -Encoding UTF8 | ConvertFrom-Json
$bin = Join-Path (Split-Path $config.editor) 'tools/ra3'
python -X utf8 tools/agent_eval/trial_d8de/replay.py $bin
if ($LASTEXITCODE) { throw '试跑失败' }
python -X utf8 tools/agent_eval/trial_d8de/test_trial.py
if ($LASTEXITCODE) { throw '复核失败' }
~~~

最终两命令均退出 0，5 个针对测试通过。report.json 来自上级 run.py，5 项自动练习通过，15 项练习未验证，20 道原题全部保留 unverified。以下为自建小样的人工记录，未推算原题通过率。除题面指定的 debug、negative 输入按要求复制执行外，各规则、反例与世界自行构造。没有提供原始业务代码或真实地图，故缺陷根因均限本样例。

|题号|结果和可复核证据|限制或阻塞|
|---|---|---|
|A01|describe 得到 UnitHelper.get_unit_from_name(name: string) 返回 Unit 或 nil。A01.source 显式判非 nil 后调用 guard.is_alive() 返回 boolean，check 成功。|未测同名复用。|
|A02|context list things 确认 Mod_Tank 是 things-1。complete=false，UnknownTrialTank 未收录，合法性未知。两次 references 只索引路径点。|无完整模组快照，无法确认模板属性和建造能力。|
|A03|自建区域占用序列为外、内、内、外、内。paid 锁使第 2 帧首次发放后资金稳定 525，含初始化共六断言。|占用为脚本输入，未测引擎区域边界。|
|A04|两波各一辆 Mod_Tank。29、30、59、60、61 帧数量 0、1、1、2、2，归属 Player_2/teamPlayer_2。仅在 30、60 创建。|停止只观察至 61，无实际模板校验。|
|A05|old 与新脚本只改 10 为 25。0、1 帧均 500，2、3 帧分别保持 510 或 525。|未覆盖未知旧图规则。|
|A06|bad 第 5 行第 64 列 E203，金额字符串改为数字，四条资金断言通过。|只覆盖此参数类型。|
|A07|bad 用大于等于导致第 3 帧 550，改为仅第 2 帧发奖后为 525。|未测读档倒退。|
|A08|bad 同时要求等于和小于 60，60、61 帧缺少 w2。移除矛盾项后第二波恢复，见 roster。|未模拟人口或生产限制。|
|A09|以第 2 帧退出为输入，active 置假但未清 pending 时第 3 帧误付至 525，清理后保持 500。|退出是本地布尔状态，未接真实退出事件、断线或多人清理。|
|A10|第 3 帧重新按名取对象并判空、判活。存活为 525，第 2 帧 destroy 或初始缺失均为 500。|延迟用定帧执行，未测同名替换。|
|A11|结算单值 0、1、2 对应未定、胜、负。bad 的 E314 反例为双真，改为负优先，Z3 证明 3 条后置条件共 9 项义务。|负优先为样例选择，未证明外部结算调用次数。|
|A12|原 cost 要求余额至少 100，保证扣 100 且非负。保留逐字前缀后新增 bonus，0 至 100 加 25，分别证明 5 和 4 项义务。|无项目旧基线，未测调用方。|
|A13|新建 MapIR 初始资金 500，独立 serve 加载并推进 3 帧，exportScenario 导出当帧资金断言，run 重放通过。|空事件场景，未经过 Viewer 图形界面。|
|A14|同一 purchase.json 两次八断言，购买截止从第 3 改为第 2 帧，唯一差异为第 3 帧玩家二从 0 至 100。另做 negative，实际 100 预期 0。|仅比较两玩家资金。|
|A15|合成匹配 buildId 的埋点日志，init.lua 第 2 行映射到 main.ts 第 1 行第 1 列。|缺实机日志和对应构建，原题阻塞。|
|A16|VM compat 留下 0 至 3 帧 500、500、525、525 基准。比对应固定该源码、版本、玩家和帧末采样，逐帧查首次差异。|无实机侧记录，禁止启动游戏，无法判断偏差。|
|A17|临时快照将 guard01 关联 things-1 的 TrialHQ。对象静态引用 2:45，参数查询 3:78 为动态，调用处第 4 行传 guard01。|建筑身份由小样指定，未获真实建筑元数据和图外引用。|
|A18|同名实例 41 从 (50,80) 移到 (100,80)，两次各五断言，抵达任务点后资金从 500 变为 525。|只改场景副本，未测地图写回。|
|A19|假定直路中心 y=50，半宽 10，树半径 5。两排 y=30、70，x=20 至 180 步长 20。几何检查净空与两两间距，VM 核对 18 个位置的 y。|未验证实际模型尺寸、寻路和地形。|
|A20|同一世界中静态定位路径点和 guard01，脚本读取存活对象与路径点坐标，相等时发奖至 525。仅将路径点 x 改至 110，资金保持 500。|临时快照与 VM 场景联动，未验证真实编辑器导入。|

开发过程中的失败也已核对。初次工具路径漏宿主子目录，空参探测返回 usage。初跑隐式判空 E212、未读取 stderr 中负例 JSON、修订时缩进错误均导致失败，已纠正。A20 首次引用检查 CTX102 提示完整玩家表缺 Player_1，已向自建快照补入该角色。另一次人工读取报告误拼 utf8-sig，改用 utf-8-sig 后核实统计。最终重放无非预期非零。
