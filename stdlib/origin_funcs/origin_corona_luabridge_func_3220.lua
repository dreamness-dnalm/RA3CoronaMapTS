--- origin_corona_luabridge_func_3220.lua
--- Created by dreamness
--- DateTime: 12/15/2024 02:58 AM

-- TODO: test, package
-- 检测当前单位的目标是否是右键目标
-- 更严谨的说法是，检测单位当前的目标是否是单位 AI 索敌模块的右键目标
-- 假如单位没有目标，或者单位 AI 没有索敌模块，或者单位索敌模块没有右键目标，会返回 nil
-- 假如单位目标与右键目标不同，也会返回 nil
-- 假如单位目标就是单位 AI 索敌模块的右键目标，会返回 1
--- @param unit_table SystemUnitTable
--- @return boolean
function ObjectIsTargetAssignedTarget(unit_table) end


-- -- 设置单位索敌时的自定义数据
-- -- 但是它不会影响当前的目标，也不会影响右键目标
-- -- 因此，设置了这个过滤器之后，可能需要手动重置目标，
-- -- 或者在 XML 里设置较短的 ReAcquireDelay，迫使单位重新索敌
-- ObjectSetCustomTargetChooserData(self, {
--   CustomFilter = CreateObjectFilter(...), -- 可选：自定义索敌过滤器，不符合该过滤器的单位不会被索敌到
--   PreferredTargetId = ObjectGetId(xxx), -- 可选：优先索敌目标的 id
--   CompareFilterList = { -- 可选：自定义索敌排序器，符合这些过滤器的单位会按照列表中的顺序被优先索敌
--     CreateObjectFilter(...),
--     CreateObjectFilter(...),
--     CreateObjectFilter(...),
--   },
-- })
-- -- 也可以清除
-- ObjectSetCustomTargetChooserData(self, nil)

-- 	-- 2025/08/30 更新：ObjectSetCustomTargetChooserData 支持更多参数
-- -- 以下列出新的参数以及它们的使用方法
-- ObjectSetCustomTargetChooserData(self, {
--   -- 仅在 CompareFilterList 没有选出更好的目标的情况下，优先选择某一个目标
--   -- 该选项与 PreferredTargetId 类似，但是 PreferredTargetIdUnlessBetter 的优先级更低。
--   -- 假如有其他单位由于 CompareFilterList 的原因被优先选择，那么 PreferredTargetIdUnlessBetter 指定的目标将会被忽略。
--   PreferredTargetIdUnlessBetter = ObjectGetId(unit),
--   -- 反向距离比较。也就是，优先选择距离较远的目标，而不再选择距离较近的目标。
--   -- 该选项只能对使用了 TargetingDistanceCompare 的单位生效（目前所有单位应该都启用了该选项）
--   ReverseRangeCompare = true,
--   -- 优先选择射程内的目标。
--   -- “射程”包括最小射程和最大射程，
--   -- 因此启用该选项的单位将不再会优先选择处于最小射程内的目标。
--   -- 这对于炮车等拥有最小射程的单位来说可能会有很大的用处。
--   PreferTargetInsideRange = true,
-- })

-- TODO: test, package
--- 设置单位索敌时的自定义数据
--- 但是它不会影响当前的目标，也不会影响右键目标
--- 因此，设置了这个过滤器之后，可能需要手动重置目标，
--- 或者在 XML 里设置较短的 ReAcquireDelay，迫使单位重新索敌
--- @param unit_table SystemUnitTable
--- @param config_table table 包含字段: CustomFilter(可选：自定义索敌过滤器，不符合该过滤器的单位不会被索敌到), PreferredTargetId(优先索敌目标的 id), CompareFilterList(可选：自定义索敌排序器，符合这些过滤器的单位会按照列表中的顺序被优先索敌), PreferredTargetIdUnlessBetter, ReverseRangeCompare, PreferTargetInsideRange
function ObjectSetCustomTargetChooserData(unit_table, config_table) end

-- TODO: test, package
--- 设置单位的目标为右键目标
--- 这个函数可能造成不可预料的副作用，请谨慎使用
--- @param unit_table SystemUnitTable
--- @param target_unit_table SystemUnitTable|nil 如果为 nil，会清除目标
function ObjectSetAssignedTarget(unit_table, target_unit_table) end


-- 【引擎机制说明】
-- 红警 3 的自动索敌延迟由单位索敌模块的内部计时器控制，该计时器记录了
-- “自上一次自动索敌以来经过的时间”。索敌逻辑遵循以下规则：
-- 1. 当单位没有自动索敌目标时：
	--    - 若经过时间 ≤ IdleScanDelay，则不会索敌；
	--    - 若经过时间 > IdleScanDelay，则触发自动索敌。
-- 2. 当单位拥有自动索敌目标时：
	--    - 若经过时间 ≤ ReAcquireDelay，则不会重新索敌；
	--    - 若经过时间 > ReAcquireDelay，则重新索敌。
-- 【函数的实际效果】
-- 调用本函数时，会根据单位当前的索敌状态调整内部计时值：
--   • 若单位有目标：内部“经过时间” = ReAcquireDelay - delay
--   • 若单位无目标：内部“经过时间” = IdleScanDelay - delay
-- 【特殊情况说明】
	-- 若在调用本函数时单位有目标（使用 ReAcquireDelay），
	-- 但之后失去了目标（切换为 IdleScanDelay），
-- 实际索敌时间会偏差为：
--   IdleScanDelay - (ReAcquireDelay - delay)
-- 因此，在这种情况下，若 (ReAcquireDelay - delay) > IdleScanDelay，单位会在下一帧立即重新索敌。

-- TODO: test, package
--- 设置单位下次索敌的延迟时间
--- @param unit_table SystemUnitTable
--- @param delay_seconds number 延迟时间，单位是秒, 0 表示下一帧立即索敌
function ObjectSetTargetChooserNextAutoAcquireDelay(unit_table, delay_seconds) end



--- 每一次调用，都会返回从上一次调用到这次调用的时间间隔，单位是纳秒
--- @return number
function HighResolutionClock() end

--- @class SystemVirtualDamageTable
--- @field AttackerId number
--- @field projectileId number
--- @field damage number
--- @field startFrame number
--- @field durationInFrames number

-- TODO: postpone, test, package
--- 获取单位的虚拟伤害（对于支持虚拟伤害的攻击者，用于避免、或故意造成火力溢出）, 目标必须拥有 ActiveBody 或者其他支持伤害的 Body 组件
--- @param unit_table SystemUnitTable
--- @return SystemVirtualDamageTable
function ObjectGetVirtualDamages(unit_table) end

-- TODO: postpone, test, package
--- 设置并替换单位的虚拟伤害
--- @param unit_table SystemUnitTable
--- @param virtual_damage_list SystemVirtualDamageTable[]
function ObjectSetVirtualDamages(unit_table, virtual_damage_list) end

-- TODO: postpone, test, package
--- 添加单位的虚拟伤害
--- @param unit_table SystemUnitTable
--- @param virtual_damage SystemVirtualDamageTable
function ObjectAddVirtualDamage(unit_table, virtual_damage) end