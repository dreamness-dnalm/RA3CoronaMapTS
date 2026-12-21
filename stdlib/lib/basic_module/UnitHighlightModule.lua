--- HighlightModule.lua
--- Created by dreamness
--- DateTime: 12/21/2024 10:11 PM

--- 单位高亮模块
UnitHighlightModule = {}

--- 单位白色闪烁 (194) unit_white_flash和unit_flash差不多
--- @param unit_name_or_table SystemUnitTable|string 单位名或单位table
--- @param seconds number 闪烁时间
UnitHighlightModule.unit_white_flash = function(unit_name_or_table, seconds)
    if type(unit_name_or_table) ~= "table" and type(unit_name_or_table) ~= "string" then
        LoggerModule.error('UnitHighlightModule.unit_white_flash', 'unit_name_or_table should be table or string')
        return
    end
    if type(seconds) ~= "number" then
        LoggerModule.error('UnitHighlightModule.unit_white_flash', 'seconds should be number')
        return
    end
    ExecuteAction("NAMED_FLASH_WHITE", unit_name_or_table, ceil(seconds))
end

-- 单位闪烁 (70) unit_white_flash和unit_flash差不多
--- @param unit_name_or_table SystemUnitTable|string 单位名或单位table
--- @param seconds number 闪烁时间
UnitHighlightModule.unit_flash = function(unit_name_or_table, seconds)
    if type(unit_name_or_table) ~= "table" and type(unit_name_or_table) ~= "string" then
        LoggerModule.error('UnitHighlightModule.unit_flash', 'unit_name_or_table should be table or string')
        return
    end
    if type(seconds) ~= "number" then
        LoggerModule.error('UnitHighlightModule.unit_flash', 'seconds should be number')
        return
    end
    ExecuteAction("NAMED_FLASH", unit_name_or_table, ceil(seconds))
end

--- @class UnitOutlineTypeEnum
UnitOutlineTypeEnum = {
    NONE = "NONE",
    YELLOW = "SELECTED",
    WHITE = "HOVER_SELECT",
    RED = "HOVER_ATTACK"
}

--- 为单位标注轮廓 (512)
--- @param unit_name_or_table SystemUnitTable|string 单位名或单位table
--- @param outline_type UnitOutlineTypeEnum 轮廓类型 
UnitHighlightModule.unit_outline = function(unit_name_or_table, outline_type)
    if type(unit_name_or_table) ~= "table" and type(unit_name_or_table) ~= "string" then
        LoggerModule.error('UnitHighlightModule.unit_outline', 'unit_name_or_table should be table or string')
        return
    end
    if type(outline_type) ~= "string" then
        LoggerModule.error('UnitHighlightModule.unit_outline', 'outline_type should be string')
        return
    end
    ExecuteAction("NAMED_OUTLINE", unit_name_or_table, outline_type)
end


-- TODO: test
--- 物体染色或闪烁着色
--- @param object_id number 物体id
--- @param color Color 颜色
--- @param pre_color_time number 颜色渐变到目标颜色的时间
--- @param post_color_time number 颜色渐变回原始颜色的时间
--- @param sustained_color_time number 持续时间
--- @param frequency number 频率
--- @param amplitude number 振幅
function UnitHighlightModule.unit_tint_color(object_id, color, pre_color_time, post_color_time, sustained_color_time, frequency, amplitude) 
    if type(object_id) ~= "number" then
        LoggerModule.error('UnitHighlightModule.unit_tint_color', 'object_id should be number')
        return
    end
    if type(color) ~= "table" then
        LoggerModule.error('UnitHighlightModule.unit_tint_color', 'color should be table')
        return
    end
    if type(pre_color_time) ~= "number" then
        LoggerModule.error('UnitHighlightModule.unit_tint_color', 'pre_color_time should be number')
        return
    end
    if type(post_color_time) ~= "number" then
        LoggerModule.error('UnitHighlightModule.unit_tint_color', 'post_color_time should be number')
        return
    end
    if type(sustained_color_time) ~= "number" then
        LoggerModule.error('UnitHighlightModule.unit_tint_color', 'sustained_color_time should be number')
        return
    end
    if type(frequency) ~= "number" then
        LoggerModule.error('UnitHighlightModule.unit_tint_color', 'frequency should be number')
        return
    end
    if type(amplitude) ~= "number" then
        LoggerModule.error('UnitHighlightModule.unit_tint_color', 'amplitude should be number')
        return
    end
    exObjectTintColor(object_id, color.r, color.g, color.b, pre_color_time, post_color_time, sustained_color_time, frequency, amplitude)
end
