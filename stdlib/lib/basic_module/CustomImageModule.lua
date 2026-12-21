--- 自定义图像模块。
--- 自定义图像与自定义按钮共用 index、移除、可见性和可用性控制接口，
--- 但使用独立的创建接口，且不支持点击事件。
CustomImageModule = {}

--- 获取一个自动的图像 index。
--- 图像和按钮使用同一个底层 index 空间，因此复用按钮模块的序列。
--- @return number
CustomImageModule.get_auto_image_id = function()
    return CustomButtonModule.get_auto_button_id()
end

--- 创建自定义图像。
--- @param index number 图像 index
--- @param texture_name string 纹理名称或 packed texture image id
--- @param x number 图像 X 坐标
--- @param y number 图像 Y 坐标
--- @param group_index number|nil 图像分组 index
--- @param align_x string X 对齐方式
--- @param align_y string Y 对齐方式
--- @param size_x number 图像宽度
--- @param size_y number 图像高度
--- @param player_name PlayerEnum|nil 玩家名，nil 表示所有玩家
--- @return number|nil, string|nil 图像 ID 与错误信息
CustomImageModule.create = function(index, texture_name, x, y, group_index, align_x, align_y, size_x, size_y, player_name)
    local position = "CustomImageModule.create"
    if type(index) ~= "number" then
        LoggerModule.error(position, "index should be a number")
        return nil
    end
    if type(texture_name) ~= "string" then
        LoggerModule.error(position, "texture_name should be a string")
        return nil
    end
    if type(x) ~= "number" then
        LoggerModule.error(position, "x should be a number")
        return nil
    end
    if type(y) ~= "number" then
        LoggerModule.error(position, "y should be a number")
        return nil
    end
    if type(group_index) ~= "number" and type(group_index) ~= "nil" then
        LoggerModule.error(position, "group_index should be a number or nil")
        return nil
    end
    if type(align_x) ~= "string" then
        LoggerModule.error(position, "align_x should be a string")
        return nil
    end
    if type(align_y) ~= "string" then
        LoggerModule.error(position, "align_y should be a string")
        return nil
    end
    if type(size_x) ~= "number" then
        LoggerModule.error(position, "size_x should be a number")
        return nil
    end
    if type(size_y) ~= "number" then
        LoggerModule.error(position, "size_y should be a number")
        return nil
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error(position, "player_name should be a string or nil")
        return nil
    end

    local config = {
        Index = index,
        TextureName = texture_name,
        X = x,
        Y = y,
        GroupIndex = group_index,
        AlignX = align_x,
        AlignY = align_y,
        SizeX = size_x,
        SizeY = size_y
    }

    local image_id = nil
    local error_message = nil
    if type(player_name) == "string" then
        image_id, error_message = exCreateCustomImageForPlayer(player_name, config)
    else
        image_id, error_message = exCreateCustomImage(config)
    end

    if image_id == 0 or error_message ~= nil then
        LoggerModule.error(
            position,
            "create custom image failed: " .. tostring(error_message)
        )
    end
    return image_id, error_message
end

--- 删除自定义图像。
--- @param index number 图像 index
CustomImageModule.remove = function(index)
    if type(index) ~= "number" then
        LoggerModule.error("CustomImageModule.remove", "index should be a number")
        return
    end
    exCustomBtnRemove(index)
end

--- 设置自定义图像可见性。
CustomImageModule.set_visibility = function(index, visibility, player_name)
    local position = "CustomImageModule.set_visibility"
    if type(index) ~= "number" then
        LoggerModule.error(position, "index should be a number")
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error(position, "player_name should be a string or nil")
        return
    end
    local value = 0
    if visibility then
        value = 1
    end
    if type(player_name) == "string" then
        exCustomBtnSetVisibilityForPlayer(player_name, index, value)
    else
        exCustomBtnSetVisibility(index, value)
    end
end

--- 设置自定义图像可用性。
CustomImageModule.set_enable = function(index, enable, player_name)
    local position = "CustomImageModule.set_enable"
    if type(index) ~= "number" then
        LoggerModule.error(position, "index should be a number")
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error(position, "player_name should be a string or nil")
        return
    end
    local value = 0
    if enable then
        value = 1
    end
    if type(player_name) == "string" then
        exCustomBtnSetEnableForPlayer(player_name, index, value)
    else
        exCustomBtnSetEnable(index, value)
    end
end

-- BUG: 实机测试中，单体颜色接口对自定义图像和自定义按钮的结果都不正确。
-- 相关封装暂时禁用，确认正确的引擎调用方式后再恢复。
-- CustomImageModule.set_color = function(index, color, player_name)
--     local position = "CustomImageModule.set_color"
--     if type(index) ~= "number" then
--         LoggerModule.error(position, "index should be a number")
--         return
--     end
--     if type(player_name) ~= "string" and type(player_name) ~= "nil" then
--         LoggerModule.error(position, "player_name should be a string or nil")
--         return
--     end
--     if type(color) ~= "number" then
--         LoggerModule.error(position, "color should be a number")
--         return
--     end
--     if type(player_name) == "string" then
--         exCustomImageSetColorForPlayer(player_name, index, color)
--     else
--         exCustomImageSetColor(index, color)
--     end
-- end

-- BUG: 实机测试中，自定义图像分组颜色接口的结果不正确。
-- 相关封装暂时禁用，确认正确的引擎调用方式后再恢复。
-- CustomImageModule.set_group_color = function(group_index, color)
--     local position = "CustomImageModule.set_group_color"
--     if type(group_index) ~= "number" then
--         LoggerModule.error(position, "group_index should be a number")
--         return
--     end
--     if type(color) ~= "number" then
--         LoggerModule.error(position, "color should be a number")
--         return
--     end
--     exCustomImageGroupSetColor(group_index, color)
-- end
