# 玩法配方

<!-- tools/skill_knowledge.py --write 自动生成 -->

每个示例都是独立入口。替换示例资源与玩家，合并时统一管理初始化、帧循环和订阅。

## 首次进入区域领奖（area）

[独立入口](../../../examples/recipes/area.ts) · basic · 区域 / 触发 / 占领

1. 核对 guard 与 Goal 名称
2. 首次命中后锁定奖励

避免把 nil 当作单位死亡。

验收时检查停留或重入不重复发奖。

- `AreaModule.is_unit_in_area` 按单位名或对象查询区域，命中返回 1。 帧内采样，nil 也可能来自无效输入。检查进入、停留、离开和单位消失。
- `MoneyModule.add_player_money` 按增量修改指定玩家资金。 在同步逻辑中只执行一次。比对同帧其他收支和余额差。

## 奖励冷却（cooldown）

[独立入口](../../../examples/recipes/cooldown.ts) · basic · 冷却 / CD / 帧 / 限流

1. 按玩家分别记录下一可用帧
2. 每帧尝试领取，成功后锁定 30 帧

避免只禁用界面而不检查逻辑。

验收时检查两名玩家在第 1、31 帧分别领取，中间不得重复。

- `MoneyModule.add_player_money` 按增量修改指定玩家资金。 在同步逻辑中只执行一次。比对同帧其他收支和余额差。

## 显示选择对话框（dialog）

[独立入口](../../../examples/recipes/dialog.ts) · basic · 对话框 / 选项 / 剧情

1. 分配编号并监听选择事件
2. 显示选项，按编号过滤回调

避免把按钮序号当作对话框编号。

验收时检查两种选择都应收到对应编号，其他窗口不响应。

- `DialogModule.get_auto_dialog_id` 分配对话框编号。 每次新建对话框时调用一次。多个窗口的编号应不同。
- `DialogModule.show_choice_dialog` 向指定玩家展示带选项的对话框。 先准备唯一编号和选项数组。核对 dialog_id、btn_index 和玩家。
- `EventSys.subscribe` 注册监听器并返回订阅编号。 初始化时注册，保留编号用于清理。重复进入阶段时每次事件只回调一次。
- `EventSys.take_over_engine_event` 接管或释放指定引擎事件源。 先订阅再接管，共享源由统一入口管理。触发真实输入并观察下一次队列派发。

## 定期发放资金（economy）

[独立入口](../../../examples/recipes/economy.ts) · basic · 经济 / 金钱 / 收入 / 奖励

1. 确认收款玩家和首发帧
2. 每次发放后推进下一次到期帧

避免每帧无条件加钱。

验收时检查第 29 帧无收入，第 30 和 60 帧各增加 100。

- `MoneyModule.add_player_money` 按增量修改指定玩家资金。 在同步逻辑中只执行一次。比对同帧其他收支和余额差。

## 事件排队与取消订阅（events）

[独立入口](../../../examples/events.ts) · basic · 事件 / 派发 / EventSys / 监听

1. 订阅自定义 wave 事件
2. 首次回调再次发出，第二帧取消监听

避免在回调中手动刷新队列。

验收时检查离线运行 5 帧，检查投递计数及延时断言。

- `EventSys.subscribe` 注册监听器并返回订阅编号。 初始化时注册，保留编号用于清理。重复进入阶段时每次事件只回调一次。
- `EventSys.emit` 把类型、来源和载荷放入事件队列。 回调内再次入队会推迟到下一帧。按帧核对 seq 和投递次数。
- `EventSys.unsubscribe` 按订阅编号移除监听。 阶段退出时清理，当前组快照仍会执行。再次发出事件，确认不再收到。

## 在路径点生成单位（spawn）

[独立入口](../../../examples/recipes/spawn.ts) · basic · 生成 / 刷兵 / 增援 / 路径点

1. 替换路径点、物体和完整队伍 ID，例如 Player_1/teamPlayer_1
2. 检查返回值后再操作单位

避免复用现存单位名。

验收时检查检查矿车归属及位置；缺失路径点时记录失败。

- `UnitCreateHelper.create_unit_at_waypoint` 按名称、物体、队伍、路径点创建单位，返回 Unit 或 nil。 在已导出路径点生成，每次使用唯一名称。核对归属、位置和创建失败分支。

## 监听顶部按钮（top-button）

[独立入口](../../../examples/recipes/top-button.ts) · basic · 顶部按钮 / UI / 点击

1. 替换纹理与显示文字
2. 按玩家和槽位绑定回调，同一组合重复绑定会替换旧监听

避免将本地点击直接当作全局授权。

验收时检查玩家一点击第 1 格仅输出一次，其他玩家或槽位无输出。

- `TopButtonModule.add_or_update_button` 创建或更新顶部栏第 1 到 6 格。 初始化时指定纹理、文案和接收玩家。检查图标及回调中的 button_index。
- `EventSys.subscribe` 注册监听器并返回订阅编号。 初始化时注册，保留编号用于清理。重复进入阶段时每次事件只回调一次。
- `EventSys.take_over_engine_event` 接管或释放指定引擎事件源。 先订阅再接管，共享源由统一入口管理。触发真实输入并观察下一次队列派发。

## 限时抵达与胜负结算（victory）

[独立入口](../../../examples/recipes/victory.ts) · intermediate · 胜负 / 胜利 / 失败 / 超时

1. 单人护送目标进入终点
2. 截止帧先判抵达，再判超时

避免并列执行两个结算分支。

验收时检查第 900 帧抵达算胜，未到则败；确认资源有效后再测试超时。

- `AreaModule.is_unit_in_area` 按单位名或对象查询区域，命中返回 1。 帧内采样，nil 也可能来自无效输入。检查进入、停留、离开和单位消失。
- `GameModule.game_over_with_victory_screen` 结束游戏并显示胜利画面。 单人关卡结算时调用。验证胜利画面只出现一次。
- `GameModule.game_over_with_defeat_screen` 结束游戏并显示失败画面。 单人关卡结算时调用。验证失败优先级与策划规则一致。

## 两波定时增援（waves）

[独立入口](../../../examples/recipes/waves.ts) · basic · 波次 / 刷兵 / 进攻

1. 用帧号区分两次生成
2. 分配独立单位名并记录失败

避免每帧重复生成同一波。

验收时检查第 30、60 帧各生成一辆，61 帧不追加。

- `UnitCreateHelper.create_unit_at_waypoint` 按名称、物体、队伍、路径点创建单位，返回 Unit 或 nil。 在已导出路径点生成，每次使用唯一名称。核对归属、位置和创建失败分支。
