OreModule = {}

-- TODO: test, package
--- 重置矿脉的 EVA 播报状态
--- @param unit_table SystemUnitTable 需要是一个有 OreNodeBody 模块的单位（例如矿脉）
OreModule.reset_ore_eva = function(unit_table)
    if type(unit_table) ~= 'table' then
        LoggerModule.error("OreModule.reset_ore_eva", "unit_table is not a table")
        return
    end
    ObjectResetOreNodeBehaviorEvaState(unit_table)
end

-- TODO: test, package
--- 设置已经开采的矿石数量
--- @param unit_table SystemUnitTable 需要是一个有 OreNodeBody 模块的单位（例如矿脉）
--- @param amount number 矿石数量
--- @param reset_eva boolean 是否重置 EVA 播报状态
OreModule.set_ore_gathered_amount = function(unit_table, amount, reset_eva)
    if type(unit_table) ~= 'table' then
        LoggerModule.error("OreModule.set_ore_gathered_amount", "unit_table is not a table")
        return
    end
    if type(amount) ~= 'number' then
        LoggerModule.error("OreModule.set_ore_gathered_amount", "amount is not a number")
        return
    end

    if reset_eva then
        OreModule.reset_ore_eva(unit_table)
    end

    ObjectSetGatheredOreAmount(unit_table, amount)
end

-- TODO: test, package
--- 获取已经开采的矿石数量
--- @param unit_table SystemUnitTable 需要是一个有 OreNodeBody 模块的单位（例如矿脉）
--- @return number 矿石数量
OreModule.get_ore_gathered_amount = function(unit_table)
    if type(unit_table) ~= 'table' then
        LoggerModule.error("OreModule.get_ore_gathered_amount", "unit_table is not a table")
        return nil
    end
    return ObjectGetGatheredOreAmount(unit_table)
end

-- TODO: test, package
--- 获取矿脉的初始数量
--- @param unit_table SystemUnitTable 需要是一个有 OreNodeBody 模块的单位（例如矿脉）
--- @return number 矿石数量
OreModule.get_ore_initial_amount = function(unit_table)
    if type(unit_table) ~= 'table' then
        LoggerModule.error("OreModule.get_ore_initial_amount", "unit_table is not a table")
        return nil
    end
    return ObjectGetInitialOreAmount(unit_table)
end

-- TODO: test, package
--- 是否启用了散矿模式
--- @return boolean
OreModule.is_loose_ore_enable = function()
    if exIsLooseOreEnable() == 1 then
        return true
    else
        return false
    end
end

-- TODO: test, package
--- 获取矿石剩余box
--- @param object_id number 物体id
--- @return number 剩余box数量
OreModule.get_tiberium_crystal_left_box_cnt = function(object_id)
    if type(object_id) ~= 'number' then
        LoggerModule.error("OreModule.get_tiberium_crystal_left_box_cnt", "object_id is not a number")
        return nil
    end
    return exTiberiumCrystalGetLeftBoxes(object_id)
end


-- TODO: package
--- 获取矿石最大box (源码里设定的)
--- @param object_id number 物体id
--- @return number 最大box数量
OreModule.get_tiberium_crystal_max_box_cnt = function(object_id)
    if type(object_id) ~= 'number' then
        LoggerModule.error("OreModule.get_tiberium_crystal_max_box_cnt", "object_id is not a number")
        return nil
    end
    return exTiberiumCrystalGetMaxBoxes(object_id)
end

-- TODO: test, package
--- 设置矿石剩余box   boxNum指定box数量
--- @param object_id number 物体id
--- @param boxNum number 剩余box数量
OreModule.set_tiberium_crystal_left_box_cnt = function(object_id, boxNum)
    if type(object_id) ~= 'number' then
        LoggerModule.error("OreModule.set_tiberium_crystal_left_box_cnt", "object_id is not a number")
        return nil
    end
    return exTiberiumCrystalSetLeftBoxes(object_id, boxNum)
end