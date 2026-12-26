# 标准库迁移

## 来源和部署

保留 [上游 Lua 1.5.2](lib) 作为行为对照和签名来源。原始游戏声明来自 origin_funcs，编译器直接解析 [engine.d.ts](native/engine.d.ts)，不把游戏原生空函数写进地图。

build.rs 根据 [order.txt](order.txt) 中的原始文件名查找 enums、modules、objects、helpers、utils 下同名的 .ts。编译器通过 `library_for` 按需编译并缓存各脚本，`library()` 获取完整库，保留原路径、原执行阶段和原顺序。编译失败将返回错误，禁止悄悄退回旧实现。测试会检查清单中的每个脚本都有 ra3ts 实现。旧 Lua 源码仅供测试对照。正式程序内嵌 ra3ts 源码与执行清单，缺少实现会返回 E402。Windows 联合发布包由 [打包脚本](../tools/package_windows.py) 封装已校验的 ra3ts、ra3vm、ra3viewer 目录，不附带标准库源码目录。

## 当前进度

- 19 个 [枚举文件](enums) 覆盖 20 张枚举表，含 PlayerEnum 和 PlayerStrEnum。
- [对象](objects) 中的 Unit、Filter、Player、Team、RichArray、StateMachine 使用原有 Lua 4 tag。对应的[辅助函数](helpers)、[调度器与每帧入口](modules)、[数学和字符串工具](utils) 已改写。[事件队列](modules/EventSys.ts)、键盘和鼠标已迁移。[存档](modules/ArchiveModule.ts)和[序列化](utils/SerializeUtil.ts)也已迁入本仓库。
- 运行 `ra3ts stdlib` 可编译检查当前安装版本的替换脚本，输出 JSON，包含两种实现的数量及每个部署路径的来源和执行阶段。在 PowerShell 中用以下命令查看尚未迁移的脚本。修改源码后可用 `cargo run --quiet -- stdlib` 查询工作区版本。

```powershell
(ra3ts stdlib | ConvertFrom-Json).scripts | Where-Object source -eq lua
```

- 共 116 个脚本，112 个初始化脚本、3 个每帧脚本、1 个默认关闭的 LuaLibAutoLoadRunner.lua。后者由读档流程启用。过滤器、事件、调度和计数器测试使用真实脚本加有限的游戏模拟。
- [api.txt](api.txt) 是可查询的签名索引。冒号表示隐式 self，点号表示静态调用。返回值之间使用逗号，联合类型使用竖线。unknown 表示不能安全推断返回类型。

## 兼容性和行为差异

- 按 manifest.json 顺序部署，保留 enabled、runOnce 和 interval。自动加载列表从清单生成，包含原手写列表遗漏的事件系统。工具保留上游文件名 RamdomHelper.lua 和公开对象名 RandomHelper。
- [示例](../examples/state.ts) 展示 RichArray 的一基索引和 StateMachine 的切换顺序。普通方言数组仍从 0 开始。首次切换时没有旧状态就跳过离开回调。
- TableUtil.get_or_default 只在 nil 时回退，保留 false。RandomHelper.choices 允许抽到最后一项。自定义文本显隐向引擎传入数值 1 或 0。
- 存档只解析序列化器生成的字面量，包括数字、布尔、nil、字符串和表。拒绝循环引用、超过 32 层的表及可执行表达式。未注册数据提供函数时保存 nil。两段数据均序列化成功后才写入。旧地图自行拼接的 Lua 表达式需要先转换为数据。
- ConfigModule.eval 会执行地图配置表达式。ChatLuaHelper.setup() 会将聊天内容作为 Lua 执行，默认不注册，只适用于受信任的离线调试，切勿在多人地图启用。

## 迁移验证

1. 先核对原 Lua 实现的返回值、可空情况、参数顺序和副作用。将签名差异记录在 contracts.txt，运行 python tools/import.py 刷新索引和原生声明。
2. 在对应的源码目录中新增同名 .ts。库模块使用 export namespace 保持原全局名。原始文件保留作为测试参照。
3. 运行 cargo test --locked。现有测试核对枚举的每个键值、已迁移模块的公开成员与类型、部署文件字节和执行顺序。每项重要操作还需添加能捕捉行为差异的测试，成员存在本身无法验证游戏效果。
4. 在目标日冕版本中检查原生调用、帧序和存档读写。保留 [上游许可](LICENSE)。

## 事件顺序与引擎回调

`EventSys.emit` 在入队时记录帧号并分配递增序号。每帧先切换待处理队列，再按入队顺序派发。回调中新发出的事件延至下一帧。每次派发先复制具体事件的监听器列表并调用，再复制并调用通配列表。因此在回调中取消同组其他监听器只影响后续事件。可用 `ra3ts run examples/events.ts 5` 检查。

`EventSys.take_over_engine_event(EventSys_EventType.UNIT_CREATE, true)` 接管单位创建回调。第一个参数传 nil 可接管全部十一类事件。关闭时传 false。上游部分注册函数会拒绝 nil，导致关闭失败。迁移版记录原回调，仅在回调仍由该适配器持有时恢复，避免覆盖地图后来安装的处理函数。鼠标坐标缺失时记录错误并跳过更新。键盘模块对无效十六进制转换结果记录错误，不向引擎传入空键码。

## 玩家和单位创建

- `PlayerModule.get_player_selected_unit_ids` 和 `get_player_formation` 都返回列表与数量。读取选择结果时可写 `const [ids, count] = PlayerModule.get_player_selected_unit_ids(PlayerEnum.Player_1);`。
- 协同控制依赖上游 future 文件中的两个可选接口。缺失时会记录错误。布尔 false 关闭协同控制，旧 Lua 调用传入数字 0 也会关闭。这一约定仅用于这个开关，普通表达式中的 0 仍为真。
- `UnitCreateHelper.create_unit_at_waypoint` 允许省略末尾的增益、持续帧数和状态。获取不到新单位时返回 nil。创建载具失败时返回两个 nil，创建乘客中途失败时记录错误并返回母单位和已装载列表，调用方可核对数量。
- 矿场按矿脉朝向偏移 180 个地图单位。单位方向与 VectorUtil 使用 number[]，下标从 0 开始。LightModule 的方向使用带 x、y、z 字段的 Vector。向量维度不符时请检查返回值是否为 nil。
- `ColorUtil.get_color_from_hex` 遇到无法解析的输入返回 nil。颜色名称可用 `color.name` 读取，颜色相等仍按原始十六进制字符串比较。

## 矩阵和单位变换

`Matrix` 表示按行存储的二维数字数组。调用 `MatrixUtil.dot(a, b, c)` 时按从左到右的顺序相乘。尺寸不匹配或没有提供矩阵时返回 nil。矩阵乘向量检查矩阵的列数，修正了上游误用行数的问题。

引擎的 12 个数值依次组成前三行，齐次矩阵最后一行补为 [0, 0, 0, 1]。写回时只传前三行。绝对平移使用世界坐标，相对平移先应用当前的 3×3 变换。欧拉角使用度数。旋转、缩放、镜像都保留原位置。`set_position_vec` 原地更新前三行，需独立副本时先调用 `HomogeneousCoordinatesUtil.copy`。

```ts
const transform: Matrix = [[1, 0, 5], [0, 1, 7]];
const point = MatrixUtil.dot_vector(transform, [2, 3, 1]);
if (point !== nil) {
    assert(point[0] === 7 && point[1] === 10);
}
```
### 从 EventHelper 迁移

TS 标准库不再提供 EventHelper。先用 `EventSys.subscribe(事件类型, handler)` 订阅，再用 `EventSys.take_over_engine_event(事件类型, true)` 接管。每帧由 EventSysRunner 派发。不要再向同一个引擎回调注册直接监听器，否则会覆盖接管。取消订阅使用 `EventSys.unsubscribe(id)`，它不会关闭其他监听者的事件源。

| EventSys_EventType 成员 | 额外启用步骤 | payload 字段 |
|---|---|---|
| CHAT_MESSAGE | 无 | player_name、msg |
| UPGRADE_COMPLETE | `UpgradeModule.enable_upgrade_complete_event(upgradeName)` | player_name、upgrade_instance_id、object_id（可空） |
| MISSION_HOTSPOT | `EventSys.watch_mission_hotspot(hotspotId, true)` | hotspot_id |

热点按注册顺序轮询，同一 ID 重复注册只保留一份，首次激活后自动移除。传 false 取消该 ID 的监视。关闭 MISSION_HOTSPOT 接管只暂停轮询，重新接管会继续监视尚未触发的 ID。

迁移原有事件时，仍需调用 `UnitModule.register_create_event`、`UnitHealthModule.register_unit_die_event`、`KeyboardModule.register_hot_key` 或 `MouseModule.enable_mouse_pos_event` 启用对应事件源。单位顶部按钮按 UNIT_TOP_BUTTON_CLICK 的 unit_id 过滤；单位创建、死亡的载荷是 ID 而不是 Unit 对象，派发时单位可能已经不存在。
