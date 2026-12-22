# ra3ts 形式化验证指南

完整可运行示例见 [examples/proofs.ts](examples/proofs.ts)。示例需要 ra3ts v0.1.1 或更高版本。Windows x64 发布包已包含 Z3，可直接运行下方的 ra3ts 命令。从源码安装时先准备 Z3。

## 证明基线和回归检查（v0.1.4）

在地图项目根目录操作。首次运行前先检查扫描范围。下列命令接受可选目录，默认当前目录，与 prove --all 使用同一套递归扫描和排除规则。每个入口都会重新验证。独立证明放在扫描范围内，避免把导出的库或其他项目混入。

```powershell
ra3ts prove --baseline .
git add ra3ts.proofs.json
# 需求或实现变更后
ra3ts prove --diff .
ra3ts prove --locked .
ra3ts prove --history .
```

基线文件含按相对路径、声明类别和名称索引的源码标记、需求编号和已接受版本的变更摘要。它会包含业务逻辑和字符串，按源码管理并与项目一起提交，勿导入地图。初次创建要求存在可验证内容且所有入口通过。已有基线不会被默认覆盖。将 `--locked` 作为 CI 构建前的独立步骤，检查通过再 build。普通 build 和 --strict-proof 不会自动比较历史。

- `--diff` 返回 changes（含 before、after 和 detail）、impacted、blocked、errors。存在规格风险时仍可成功输出报告。编译或证明失败会非零退出，报告在 stderr。`--locked` 还会拦截 blocked、空项目或没有验证内容的项目。
- `// @requirement ECON-01` 单独写在顶层函数、类、prove 或 model 前，可连续写多个。删除受保护声明、改变编号、改动独立证明、受保护类、循环标注、断言或模型均需审核。移动或改名按删旧增新处理。新增验证通过的证明应在审核后纳入基线。
- 对同名同签名的简单标量函数，Z3 检查旧前提能否推出新前提（E345），并在旧输入范围内检查新保证能否推出旧保证（E346）。比较采用任意合法返回值，独立于当前函数体。等价或更强的保证可通过。数组、可选参数、依赖外部函数等无法判定的规格变更按 reviewRequired 处理。
- impacted 依据新旧代码中的名称引用和导入别名传递推算，可能误报同名符号或漏掉动态调用，不用于跳过验证。基线比较不保证普通实现行为等价。修改辅助函数时仍须审阅依赖它的证明。
- `--history` 只读已接受的历史。失败的尝试在本次报告中，不改变基线。确认需求变更后显式执行 `ra3ts prove --baseline . --update`，复核 Git 差异并提交。更新不能跳过失败的验证。该文件可被编辑，CI 还应审核基线文件本身。E343 表示基线或参数问题，E344 表示检查未通过。

### 状态模型与函数实现

```ts
// @requirement FLOW-01
function step(state: int): int
    requires state >= 0 && state <= 1;
{
    return 1;
}
// @requirement FLOW-01
model Mission implements step {
    state Ready initial;
    state Done;
    transition Ready -> Done;
    prove eventually { Ready implies Done; }
}
```

状态按声明顺序从 0 编号。这里 Ready 为 0，Done 为 1。无出边状态隐含自环。验证器用 Z3 检查先前声明的、可内联的单参数纯整数函数对每个声明状态均产生允许的后继。改为 return 0 会出现 E333。检查覆盖未到达的声明状态，但不要求每条可选边都被实现。它不推断实际帧代码是否调用了该函数，也不证明引擎事件与模型一致。未绑定函数的 model 仍只验证模型本身。

## 证明优先的开发流程

先把胜负互斥、奖励上限等需求写成 `prove` 或有限状态 `model`。用反例修正规则，再为纯函数写契约和实现。最后接入引擎，在关键帧前后运行断言。需求证明不会自动约束另一段实现，应在实际函数上声明 `ensures`。

```powershell
ra3ts prove examples/proofs.ts
ra3ts prove --all examples
ra3ts coverage examples/proofs.ts
ra3ts verify examples/proofs.ts 5
ra3ts build examples/proofs.ts target/verified --strict-proof
```

- `prove FILE` 与 `check` 共用类型检查和验证器，不执行地图。检查成功时仍须看 proofCases、solverChecks 和 temporalProperties，三者都为零表示没有执行证明。
- `prove --all [DIR]` 默认扫描当前目录，按路径排序，每个 .ts 文件作为独立入口并解析其依赖。共享依赖可能重复验证，不能把各入口的检查数当作去重总数。跳过符号链接、隐藏目录、target、node_modules、dist、out、stdlib、vendor 和 .d.ts。空目录报 E342。失败时 stderr 的 errors 汇总全部失败入口，entries 保留成功入口。
- `coverage FILE` 先执行检查，再统计该入口和导入模块的具名函数、显式构造函数及方法。已验证的 requires、ensures 或类不变量计为覆盖。仅有 int、循环检查或独立 prove 不计入。匿名回调、frame、宿主声明和标准库不计入。无函数时 percent 为 null。覆盖率不衡量契约强度，只有前置条件无法保证返回值正确。
- `ra3ts build main.ts out --strict-proof --core rules --core src/economy.ts` 对入口依赖中指定的文件或目录要求全部覆盖。路径相对当前工作目录，可重复指定。省略 --core 时检查整个入口依赖图。未覆盖或无函数报 E340，每个指定范围必须匹配函数，否则报 E341。失败时不写入地图，之前的输出仍可能存在。可与 --full-stdlib 同用。范围外已有的证明仍必须通过。
- `verify FILE [FRAMES]` 检查成功后离线执行，默认一帧，0 只运行初始化。成功时 stdout 输出单个 JSON，含帧数、证明报告和覆盖率。脚本 print 静默，需要日志时使用 run。离线通过仍需实机验证引擎假设。
- v0.1.2 支持以上命令。已发布的 v0.1.1 使用下方基础命令。

## 环境与命令

```powershell
python -m pip install --user z3-solver
cargo install --path . --locked
ra3ts check examples/proofs.ts
ra3ts run examples/proofs.ts 2
ra3ts build examples/proofs.ts target/proofs
```

数值验证调用 Z3 命令行程序。本机测试使用 Z3 5.5.0。可设置 `$env:RA3TS_Z3` 指向可信的 z3.exe 绝对路径。未设置时依次查找 ra3ts 可执行文件同目录、Windows 用户的 Python/bin 和 PATH。纯布尔枚举、有限模型检查和运行已生成的 Lua 无需求解器。

check、build 和 run 共享编译验证入口。失败时返回非零退出码及 JSON 诊断，build 不生成新包，也不会删除旧包。成功时 check 输出以下数据。

| 字段 | 含义 |
|---|---|
| proofCases | 原有 Lua 4 VM 布尔穷举的输入组合总数 |
| solverChecks | 数值检查次数，包含入口可满足性、路径安全及契约检查 |
| temporalProperties | 显式模型中验证的时序属性数 |
| verification | 分项结果、引擎假设、可达状态数等 |

编译通过只说明登记的检查通过。空清单不能解释成整个程序已经得到验证。

## P0 数值和契约

```ts
function reward(level: int): int
    requires level >= 1 && level <= 100;
    ensures result == level * 100;
{
    return level * 100;
}

prove capped(n: int)
    requires n >= 1 && n <= 100;
{
    return reward(n) <= 10000;
}
```

- 每条 requires 是入口约束。验证器先检查约束是否有解，再证明所有可达返回路径满足每条 ensures。result 表示返回值，old(x) 或 old(this.money) 读取入口值。普通名字在后置条件中表示退出值。
- int 是验证子集中的精确整数，范围为 ±9007199254740991，在 Lua 中仍是 number。整数加减乘和余数需要证明中间值也在范围内。除法产生 number。number 使用 IEEE 754 双精度、最近偶数舍入，要求输入和结果有限。目标游戏若采用不同的精度，需要重新核对这些结论。
- 带契约或 int 签名的普通函数进入符号验证。支持标量、可空参数、int[]、局部变量、顺序赋值、if/else、三元表达式、短路、assert 和部分先前声明的非递归标量函数。未建模操作会拒绝验证。复杂程序宜先提取较小的纯规则函数。int 目前用于验证签名、受检局部变量和类字段，普通地图脚本继续使用 number。
- 受检函数内的直接标量调用和可以静态求值的外部字面量调用会检查前置条件。普通脚本的动态调用、类方法入口等保留运行时类型、数值范围和 requires 断言。int[] 入口逐项检查，成本随数组长度增加。证明主体、后置条件、归纳条件和模型不进入地图。
- 检查除零、空值使用、数组读取和写入的边界。受检数组按零基索引，需要证明 `0 <= i && i < a.length`。写入限单一数组上的元素替换。归纳循环不支持数组写入。普通数组读取仍可能是 nil，普通脚本中不会自动对任意动态表达式求解。

## P1 对象、循环和标准库

- 含 invariant 的类在构造后建立不变量，各方法以它为入口假设，并在所有正常退出路径重新证明它。字段限 private 或 readonly 标量，需要显式构造器。检查依赖于通过 ra3ts 接口使用对象，手写 Lua 直接改表可能破坏假设。
- while 必须提供 invariant 和 decreases。先证明入口，再用新的符号表示可能被修改的变量。对任意满足不变量且循环条件成立的状态，证明一步后不变量仍成立，整数度量在循环头非负并严格下降。退出后使用不变量与条件为假的事实。归纳体暂不支持 break、continue 或提前返回。
- [stdlib/safety.txt](stdlib/safety.txt) 登记了顶栏按钮位置 1 至 6 和调度帧数 1 至 2147483647 的参数约束。普通调用检查可识别的字面量，验证函数中支持已登记的数值参数表达式。GetFrame 的整数范围是建模假设，显示在 assumptions 中。调度帧数上限是验证模型选取的保守范围。没有证明游戏原生函数的实现或全部标准库行为。

## P2 有限状态和跨帧性质

```ts
model Mission {
    state Waiting initial;
    state Running { started };
    state Done { finished };
    transition Waiting -> Running;
    transition Running -> Done;
    prove always { !(started && finished); }
    prove next { Waiting implies Running; }
    prove eventually { started implies finished; }
}
```

每个 state 声明状态名和当帧为真的标志，其余标志为假。只有一个 initial。每条 transition 表示一个可能的下一帧，可声明多个后继。无出边的状态永久停留在自身。若允许等待，必须显式添加等待边。最多 4096 个状态。

- always 检查所有可达状态。next 检查触发状态的每一个直接后继。eventually 要求从每一个可达的触发状态出发，所有路径最终满足目标，允许当前帧已经满足。省略 implies 时后两者从初始状态检查。
- 给 Running 添加自身到自身的转移，模型就允许永远等待。eventually 将返回 E331，trace 给出路径，loopStart 是重复段的零基起点。不默认假定公平调度。
- 结论仅覆盖显式模型。验证器不会自动从 frame、StateMachine、地图事件或引擎提取转移关系。模型必须覆盖实际可能发生的每一种转移，才能用于分析真实地图。

## 诊断和边界

| 错误码 | 含义 |
|---|---|
| E303 | 命题存在反例。Z3 反例中 variables 将符号映射回源码名，values 使用 SMT-LIB 表示 |
| E310 | 无法启动求解器、超时、unknown 或验证资源超限，结论未定 |
| E311 / E312 | 入口矛盾或超出当前验证子集 |
| E313 / E314 | 调用不满足前置条件，或断言、后置条件失败 |
| E315 至 E319 | 除零、越界、空值、数值范围及标准库参数问题 |
| E320 至 E323 | 类不变量、循环初始条件、归纳保持、终止度量失败 |
| E330 至 E332 | 模型声明无效、属性反例、触发条件不可达 |

每个求解查询设置 5 秒限时，Z3 进程另设 10 秒限时。验证依赖词法分析、符号建模、编译器、Z3、修改版 Lua VM 和显式假设。它没有证明编译器自身的语义等价性，也不替代游戏内测试。

## 地图事实与基线

见 [MapFacts、证明示例与快照变更流程](PROJECT_CONTEXT.md)。带项目上下文运行 prove --locked 时，快照变化会阻止沿用旧基线。审阅 --diff 后才能决定是否显式更新。构建后可使用 build --check-build 只读比对产物。


## 资源事实与证明（0.2.1）

[资源事实示例](examples/resources/main.ts) 与 [快照](examples/resources/context.json) 演示存在和否定证明。environmentHash 和逐项事实都进入快照与 Mod 摘要，变化会使旧基线和构建失效。按 [项目上下文协议](PROJECT_CONTEXT.md) 重新核对后再执行 prove --diff 和 prove --locked。未知事实不能作为否定前提。

## 契约覆盖与动态调用

`coverage` 保留 covered 与 percent，增加 requires、ensures、invariant 三个函数计数。每个函数可同时计入多项。functions 中有对应的布尔值。仅有 requires 或类不变量仍满足原有 --strict-proof。

`ra3ts build main.ts out --strict-ensures --core rules` 要求范围非空且每个具名函数都有已验证的显式后置条件，否则报 E348。可以重复 --core，省略时覆盖整个入口依赖图，包括构造器。此检查不判断后置条件是否足够强，也不能证明独立模型覆盖了全部游戏事件。

已支持对直接调用的封闭布尔表达式（比较、相等、逻辑运算）检查前置条件。验证报告中的 runtimeChecks 列出受检函数外部、参数超出常量检查范围的直接调用位置和前置条件数。入口仍执行运行时检查。此列表不统计全部方法、回调或间接调用。
