# 地图模式与诊断

## 单位与资源

```ts
const guard = UnitHelper.get_unit_from_name("guard");
if (guard !== nil && guard.is_alive()) {
    print(guard.name);
}
```

guard 是示例名称。使用地图中实际存在的命名单位。若单位在后续帧生成，在触发时重新查询。不要把首次查到的 nil 永久缓存。使用 `ra3ts api ThingEnum` 查询枚举。离线示例的单位 ID 与资源不能作为实机前提。

### 单位身份与血量

- `unit.id` 是运行时对象 ID。`unit.get_instance_id()` 读取模板 ID，同模板的多个单位可以相同。按对象查询用 `UnitHelper.get_unit_from_id(unit.id)`。
- `unit.unit_table` 是引擎句柄。按 ID 或句柄构造 Unit 时，助手会调用 `SET_UNIT_REFERENCE`，传入 `name_temp_name__id_<ID>` 和句柄。若只需句柄，可用 `UnitModule.from_id` 避免命名。重名和重绑行为尚未实机确认。
- `unit.get_health()` 读当前值，`unit.get_max_health()` 用运行时 ID 调用 `exObjectGetMaxHealth` 读当前上限（找不到对象时原生返回 -1）。初始值另用 `ObjectGetInitialHealth(unit.unit_table)` 或 `ObjectGetInitialHealth(unit.id)`。写入整数血量用 `unit.set_health(100)`，封装会将句柄转换为原生接口要求的数字 ID。
- 创建事件按新对象 ID 分发，死亡事件按死亡对象 ID 分发。载荷中的 `*_object_instance_id` 是模板 ID，`owner_player_name` 是所属玩家名。死亡时攻击者 ID 可为空，即使有攻击者 ID，查不到对象时其模板 ID 也可为空。

## 事件和调度

```ts
let hits = 0;
function later(): void {
    hits++;
}
SchedulerModule.delay_call(later, 2, nil);
frame {
    if (GetFrame() >= 3) { assert(hits === 1); }
}
```

调度间隔使用正整数。传 nil 参数时回调不接收参数。事件订阅回调使用 `(event: MapEvent): void`，保存订阅 ID 以便取消订阅。派发中新增的事件要到后续帧处理。发布包的 examples/events.ts 演示了检查时序的方法。

## 契约和证明

从 v0.1.1 开始可以验证数值契约。Windows 包中的 z3.exe 放在 ra3ts.exe 旁边，或让 RA3TS_Z3 指向可信的求解器。纯布尔穷举和显式状态模型不需要 Z3。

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

将游戏副作用与纯规则拆开。int 需要证明中间值也在双精度精确整数范围内。循环用 invariant 与 decreases，类不变量使用 private 或 readonly 标量。模型中一条 transition 表示一步，显式写出允许等待的自环。always 检查所有可达状态，next 检查直接后继，eventually 检查所有路径最终到达。模型必须人工覆盖实际转移。

检查报告分别读取 proofCases、solverChecks、temporalProperties 和 verification 中的 assumptions。没有登记检查时不能声称已证明地图安全。

## 按错误码定位

| 错误 | 优先处理 |
|---|---|
| E201 / E203 / E205 | 检查声明顺序、参数类型、返回值和枚举，避免用 any 掩盖错误 |
| E210 / E211 / E217 | 查 api，核对隐式 self、可选参数、回调参数和返回类型 |
| E212 / E245 / E246 | 先判空，避免写入捕获变量，检查数组下标和长度 |
| E250 至 E254 | 排查循环导入、导出名称、别名冲突和导入绑定写入 |
| E303 / E313 至 E319 | 用 counterexample 重现，核对调用前提、返回值、除数、索引和范围 |
| E310 至 E312 | 区分求解器不可用、前提矛盾及语法超出验证子集 |
| E320 至 E323 | 分别检查类不变量、循环入口、一步保持和度量递减 |
| E330 至 E332 | 检查模型声明、trace 和 loopStart，确认触发条件可达 |
| E501 / E502 | 按 stage、frame、path 缩小到初始化、帧执行或缺失的引擎模拟 |

进一步查阅 [语法对照](../../../SYNTAX.md) 与 [验证指南](../../../VERIFICATION.md)。
