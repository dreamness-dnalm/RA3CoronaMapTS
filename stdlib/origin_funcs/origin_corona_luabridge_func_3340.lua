-- 切换单位 LocomotorSet
-- 【功能说明】
-- 单位可以有多种 LocomotorSet（移动方式），具体取决于单位的 XML 源码。
-- 例如天狗就有 NORMAL（地面/水面）和 SUPERSONIC（飞行）两种 LocomotorSet。
-- 使用 ObjectChooseLocomotorSet 可以在这些 LocomotorSet 之间切换。
-- 假如切换成功，返回 1；
-- 假如切换失败（例如指定的 LocomotorSet 不存在），返回 nil + 错误信息。
-- 【注意事项】
-- NORMAL 与 NORMAL_UPGRADED 被游戏引擎特殊处理，
-- 游戏有时候会把这两种类型视为同一种，因此不一定总是能从 NORMAL_UPGRADED 切换到 NORMAL。
-- 可用的 LocomotorSet 类型可参考游戏的 XSD 定义。
-- 建议查看单位的 XML 源码以确认实际可用的 LocomotorSet。

-- TODO: postpone, test, package
--- 切换单位 LocomotorSet
--- @param self SystemUnitTable 单位
--- @param locomotor_set string 移动方式
--- @return number|nil 返回 1 表示成功，返回 nil 表示失败
function ObjectChooseLocomotorSet(self, locomotor_set) end


--- 获取单位的 InstanceId
--- @param self SystemUnitTable 单位
--- @return number 单位的 InstanceId
function ObjectGetInstanceId(self) end

--- 获取单位的 InstanceId HexString
--- @param self SystemUnitTable 单位
--- @return string 单位的 InstanceId HexString
function ObjectGetInstanceIdHexString(self) end

-- -- 获取单位的 InstanceId（增援代码）
-- -- 与 EnhancerCorona 的 exObjectGetInstanceId 类似，但不会有负数的问题
-- if ObjectGetInstanceId(self) == 2739059666 then
--     -- ...
--   end
--   if ObjectGetInstanceId(self) == FastHash("CelestialAttackerAircraftFireProjectile") then
--     -- ...
--   end
--   -- ObjectGetInstanceIdHexString 等价于 format("%X", ObjectGetInstanceId(self))，但性能更好一些
--   if ObjectGetInstanceIdHexString(self) == "8D0A384A" then
--     -- ...
--   end

-- 贝塞尔抛射体修改
-- 提供两种方式修改贝塞尔抛射体行为：
-- - 全局修改（推荐）：对指定 GameObject 类型的所有抛射体生效
-- - 实时修改：对单个抛射体实例进行操作

----------------------------------------------------
-- 1. 全局贝塞尔抛射体修改
----------------------------------------------------
-- 注册贝塞尔抛射体修改规则。
-- 该函数只需要在游戏开始时调用一次，对整局游戏生效。
-- 因此不需要重复注册相同修改。
-- 参数说明：
-- GameObject        : string, 抛射体所属单位 ID
-- 左右漂移修改：
-- SidewaysDriftMin  : number, 抛射体在贝塞尔曲线 P1 控制点的左右漂移最小值，负数表示向左
-- SidewaysDriftMax  : number, 抛射体在贝塞尔曲线 P1 控制点的左右漂移最大值
-- SidewaysDrift2Min : number, 抛射体在贝塞尔曲线 P2 控制点的左右漂移最小值
-- SidewaysDrift2Max : number, 抛射体在贝塞尔曲线 P2 控制点的左右漂移最大值
-- 注意：抛射体必须在 XML 内定义有非零 SidewaysDrift，否则左右漂移修改将不会生效。
-- 目前暂时仅支持修改左右漂移参数，未来可以增加更多可修改的参数以及功能。

-- TODO: postpone, test, package
--- 注册贝塞尔抛射体修改规则
--- @param config table 配置
--- @field GameObject string 抛射体所属单位 ID
--- @field SidewaysDriftMin number 抛射体在贝塞尔曲线 P1 控制点的左右漂移最小值，负数表示向左
--- @field SidewaysDriftMax number 抛射体在贝塞尔曲线 P1 控制点的左右漂移最大值
--- @field SidewaysDrift2Min number 抛射体在贝塞尔曲线 P2 控制点的左右漂移最小值
--- @field SidewaysDrift2Max number 抛射体在贝塞尔曲线 P2 控制点的左右漂移最大值
function RegisterBezierModification(config) end

----------------------------------------------------
-- 2. 实时修改单个抛射体
----------------------------------------------------
-- 若条件允许，建议请求让 RegisterBezierModification 增加更多的参数与功能，
-- 而不是用 Lua 实时修改单个抛射体，因为实时修改性能消耗更大，还可能引起抛射体行为异常。
-- RegisterBezierModification 由 C++ 实现，性能更高，并且可以同时对所有同类型抛射体生效
-- 注意事项：
-- 第一个参数必须是拥有 BezierProjectileBehavior 的单位，否则函数调用会失败。
-- 如果单位有多个 BezierProjectileBehavior，则只对第一个抛射体模块进行操作。
-- 实时修改在以下情况可能不会立即更新抛射体路径：
-- 1. 抛射体在 XML 代码里被设定为不追踪目标
-- 2. 抛射体的追踪目标已死亡或存在
-- 因此有时候可能会需要用 ObjectForceBezierProjectileMakeNewPath 重建贝塞尔路径。

-- TODO: postpone, test, package
--- 获取贝塞尔路径起点
--- @param projectile SystemUnitTable 抛射体
--- @return number, number, number 起点 X, Y, Z
function ObjectGetBezierProjectileBeginPoint(projectile) end

-- TODO: postpone, test, package
--- 获取贝塞尔路径终点
--- @param projectile SystemUnitTable 抛射体
--- @return number, number, number 终点 X, Y, Z
function ObjectGetBezierProjectileEndPoint(projectile) end

-- TODO: postpone, test, package
--- 获取贝塞尔路径目标单位 ID
--- @param projectile SystemUnitTable 抛射体
--- @return number 目标单位 ID
function ObjectGetBezierProjectileTargetId(projectile) end



-- TODO: postpone, test, package
--- 设置贝塞尔路径起点
--- @param projectile SystemUnitTable 抛射体
--- @param newBeginX number 起点 X
--- @param newBeginY number 起点 Y
--- @param newBeginZ number 起点 Z
function ObjectSetBezierProjectileBeginPoint(projectile, newBeginX, newBeginY, newBeginZ) end

-- TODO: postpone, test, package
--- 设置贝塞尔路径终点
--- @param projectile SystemUnitTable 抛射体
--- @param newEndX number 终点 X
--- @param newEndY number 终点 Y
--- @param newEndZ number 终点 Z
function ObjectSetBezierProjectileEndPoint(projectile, newEndX, newEndY, newEndZ) end

-- TODO: postpone, test, package
--- 设置贝塞尔路径目标单位 ID
--- @param projectile SystemUnitTable 抛射体
--- @param newTargetId number 目标单位 ID
function ObjectSetBezierProjectileTargetId(projectile, newTargetId) end


-- 获取贝塞尔进度
-- 在初始状态下，
-- distanceTraveled 代表抛射体在曲线上已经飞行的距离；
-- curveSpeed 代表抛射体在曲线上的移动速度，也就是 distanceTraveled 的变化率；
-- pathPointIndex 代表当前处于的采样点。
-- pathPointCount 代表采样点总数，通常在 1 到 42 之间，具体取决于路径长度和引擎设置。
-- TODO: postpone, test, package
--- 获取贝塞尔进度
--- @param projectile SystemUnitTable 抛射体
--- @return number, number, number, number 距离飞行距离, 曲线速度, 采样点索引, 采样点总数
function ObjectGetBezierProjectileProgress(projectile) end
-- 假如只需要前几个参数，可以只获取它们，后面的参数会被忽略（正常 lua 语法）


-- TODO: postpone, test, package
--- 设置贝塞尔进度
--- @param projectile SystemUnitTable 抛射体
--- @param newDistanceTraveled number 距离飞行距离
--- @param newCurveSpeed number 曲线速度
--- @param newPathPointIndex number 采样点索引
function ObjectSetBezierProjectileProgress(projectile, newDistanceTraveled, newCurveSpeed, newPathPointIndex) end

-- 设置新的贝塞尔进度，可以设置三个参数：
-- distanceTraveled 代表抛射体在曲线上已经飞行的距离；
-- curveSpeed 代表抛射体在曲线上的移动速度，也就是 distanceTraveled 的变化率；
-- pathPointIndex 代表当前处于的采样点。（请注意 pathPointCount 是只读的，无法直接修改）
-- 这三个参数都是可选的，假如为 nil 则表示不修改该参数。
-- ObjectSetBezierProjectileProgress(projectile, nil, nil, nil)
-- -- 在初始状态下，可以仅通过设置 distanceTraveled 来调整抛射体在路径上的位置，
-- -- 而不需要调整 curveSpeed 和 pathPointIndex。
-- -- 在初始状态下，游戏引擎可以根据 distanceTraveled 的值，自动调整 pathPointIndex
-- ObjectSetBezierProjectileProgress(projectile, newDistanceTraveled)
-- -- 但在最终状态下（curveSpeed 等于 special speed），
-- -- 游戏引擎会直接无视 distanceTraveled 和 curveSpeed，每帧把 pathPointIndex 增加 1 来推进抛射体飞行，
-- -- 因此在这种状态下，必须直接调整 pathPointIndex 来改变抛射体在曲线上的位置。
-- ObjectSetBezierProjectileProgress(projectile, nil, nil, newPathPointIndex)

-- TODO: postpone, test, package
--- 强制抛射体重新计算飞行路径
--- @param projectile SystemUnitTable 抛射体
function ObjectForceBezierProjectileMakeNewPath(projectile) end

-- 强制抛射体重新计算飞行路径
-- ObjectForceBezierProjectileMakeNewPath(projectile)
-- 注意：
-- 1. 该函数性能开销较大，请避免频繁调用。
-- 2. 引擎通常不会期望路径在 Lua 执行期间被重建，
--    因此重建路径后不保证抛射体行为完全稳定。

-- ObjectForceBezierProjectileMakeNewPath 高级参数
-- 支持两个可选参数：
-- fullRebuild
--   false：
--     仅根据新的起点/终点对曲线进行局部调整。
--   true：
--     完全重新构建贝塞尔轨迹，包括：
--     - 所有控制点重新计算
--     - 随机参数重新生成
--     - 内部路径采样点数组长度可能变化
--     有可能导致贝塞尔模块不稳定。
-- straightLine
--   true  ：使用直线路径
--   false ：使用正常贝塞尔曲线
-- （推测 straightLine 参数可能与黑洞装甲 / 护盾 / 导弹偏转的机制有关，尚未验证）
--
-- 贝塞尔模块正常状态下自身在更新路径时使用参数：
--   fullRebuild = false
--   straightLine = false
-- WeaponTemplate 中可用于偏转导弹的 ScatterProjectileNugget 使用参数：
--   fullRebuild = true
--   straightLine = false
-- ScatterProjectileNugget 在重建曲线之前会：
-- 1. 把抛射体设为 UNATTACKABLE 状态，
--    以确保抛射体未来不会再重新被 ScatterProjectileNugget 重建路径
-- 2. 把起点设为抛射体的当前位置
-- 3. 重设一个新的终点
-- 4. 还会把贝塞尔曲线的采样点序号进行重置为第一个点（请参见 ObjectSetBezierProjectileProgress 函数）
--
-- 如果使用不同参数，
-- 行为可能与引擎默认逻辑产生差异，
-- 从而产生冲突、导致抛射体行为异常。
-- local fullRebuild = false
-- local straightLine = false
-- ObjectForceBezierProjectileMakeNewPath(
--     projectile,
--     fullRebuild,
--     straightLine
-- )

----------------------------------------------------
-- 3. 调试接口（仅用于调试）
----------------------------------------------------
-- 获取贝塞尔路径调试数据
-- TODO: postpone, test, package
--- 获取贝塞尔路径调试数据
--- @param projectile SystemUnitTable 抛射体
--- @return table 调试数据
function ObjectGetBezierProjectileDebugData(projectile) end


-- -- 注意：
-- -- 该函数性能较差，仅建议用于调试。
-- -- 示例：
-- local debugData = ObjectGetBezierProjectileDebugData(projectile)
-- local projectileId = ObjectGetId(projectile)
-- local projectileTypeId = ObjectGetInstanceId(projectile)
-- local p0x, p0y, p0z = ObjectGetBezierProjectileBeginPoint(projectile)
-- local p3x, p3y, p3z = ObjectGetBezierProjectileEndPoint(projectile)
-- local debugText = format(
--   "Bezier#%d instance id %X, special speed %.2f\n"
--   .. "curve speed %.2f, curve distance traveled %.2f\n"
--   .. "BezierP0 (%.2f, %.2f, %.2f), BezierP1 (%.2f, %.2f, %.2f)\n"
--   .. "BezierP2 (%.2f, %.2f, %.2f), BezierP3 (%.2f, %.2f, %.2f)\n"
--   .. "current path point index %d / %d\n",
--   projectileId,
--   projectileTypeId,
--   debugData.SpecialSpeed,
--   debugData.CurveSpeed,
--   debugData.CurveDistanceTraveled,
--   p0x, p0y, p0z,
--   -- 经过实测，发现贝塞尔模块的控制点 P1 和 P2 总是实时计算、
--   -- 大部分情况下并不会缓存在贝塞尔模块内
--   -- 因此此处得到的 P1 和 P2 可能会是 0
--   debugData.P1X, debugData.P1Y, debugData.P1Z,
--   debugData.P2X, debugData.P2Y, debugData.P2Z,
--   p3x, p3y, p3z,
--   debugData.PathPointIndex,
--   debugData.PathPointCount
-- )
-- for i = 1, debugData.PathPointCount, 1 do
--   local pathPoint = debugData.PathPoints[i]
--   debugText = debugText .. format(
--     "  PathPoint %d: (%.2f, %.2f, %.2f)\n",
--     i,
--     pathPoint.X,
--     pathPoint.Y,
--     pathPoint.Z
--   )
-- end
-- exCreateCustomText({
--   Index = 1,
--   Content = debugText,
--   X = 50,
--   Y = 50,
--   Color = HexToUInt32("FFFFFF"),
--   Size = 15,
--   AlignX = "left",
--   AlignY = "top",
-- })