CustomTextModule = {}

CustomTextModule._meta = {
    auto_index = 1
}

--- 获取一个自动的文本id
--- @return number
CustomTextModule.get_auto_text_id = function()
    CustomTextModule._meta.auto_index = CustomTextModule._meta.auto_index + 1
    return CustomTextModule._meta.auto_index
end

--- 创建自定义文本
--- @param index number 文本索引
--- @param content string 文本内容
--- @param x number 文本x坐标
--- @param y number 文本y坐标
--- @param color Color 文本颜色
--- @param size number 文本大小
--- @param align_x string 文本对齐方式
--- @param align_y string 文本对齐方式
--- @param player_name PlayerEnum|nil 玩家名字, nil则针对所有玩家
CustomTextModule.create_text = function(index, content, x, y, color, size, align_x, align_y, player_name)
    if type(index) ~= "number" and index ~= nil then
        LoggerModule.error('CustomTextModule.create_text', 'index should be a number or nil')
        return
    end
    if index == nil then
        index = CustomTextModule.get_auto_text_id()
    end
    if type(content) ~= "string" then
        LoggerModule.error('CustomTextModule.create_text', 'content should be a string')
        return
    end
    if type(x) ~= "number" then
        LoggerModule.error('CustomTextModule.create_text', 'x should be a number')
        return
    end
    if type(y) ~= "number" then
        LoggerModule.error('CustomTextModule.create_text', 'y should be a number')
        return
    end
    if type(color) ~= "table" then
        LoggerModule.error('CustomTextModule.create_text', 'color should be a table')
        return
    end
    if type(size) ~= "number" then
        LoggerModule.error('CustomTextModule.create_text', 'size should be a number')
        return
    end
    if type(align_x) ~= "string" then
        LoggerModule.error('CustomTextModule.create_text', 'align_x should be a string')
        return
    end
    if type(align_y) ~= "string" then
        LoggerModule.error('CustomTextModule.create_text', 'align_y should be a string')
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error('CustomTextModule.create_text', 'player_name should be a string or nil')
        return
    end

    local config = {
        Index = index,
        Content = content,
        X = x,
        Y = y,
        Color = color.dec_value,
        Size = size,
        AlignX = align_x,
        AlignY = align_y,
    }

    if type(player_name) == "string" then
        exCreateCustomTextForPlayer(player_name, config)
    elseif type(player_name) == "nil" then
        exCreateCustomText(config)
    else
        LoggerModule.error('CustomTextModule.create_text', 'player_name type error:' .. type(player_name))
        return nil
    end
    return index
end

--- 更新自定义文本文本
--- @param index number 文本索引
--- @param content string 文本内容
--- @param player_name PlayerEnum|nil 玩家名字, nil则针对所有玩家
CustomTextModule.update_text = function(index, content, player_name)
    if type(index) ~= "number" then
        LoggerModule.error('CustomTextModule.update_text', 'index should be a number')
        return
    end
    if type(content) ~= "string" then
        LoggerModule.error('CustomTextModule.update_text', 'content should be a string')
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error('CustomTextModule.update_text', 'player_name should be a string or nil')
        return
    end
    if type(player_name) == "string" then
        exCustomTextUpdateTextForPlayer(player_name, index, content)
    elseif type(player_name) == "nil" then
        exCustomTextUpdateText(index, content)
    else
        LoggerModule.error('CustomTextModule.update_text', 'player_name type error:' .. type(player_name))
        return
    end
end

--- 更新自定义文本位置
--- @param index number 文本索引
--- @param x number 文本x坐标
--- @param y number 文本y坐标
--- @param align_x string 文本对齐方式
--- @param align_y string 文本对齐方式
--- @param player_name PlayerEnum|nil 玩家名字, nil则针对所有玩家
CustomTextModule.update_pos = function(index, x, y, align_x, align_y, player_name)
    if type(index) ~= "number" then
        LoggerModule.error('CustomTextModule.update_pos', 'index should be a number')
        return
    end
    if type(x) ~= "number" then
        LoggerModule.error('CustomTextModule.update_pos', 'x should be a number')
        return
    end
    if type(y) ~= "number" then
        LoggerModule.error('CustomTextModule.update_pos', 'y should be a number')
        return
    end
    if type(align_x) ~= "string" then
        LoggerModule.error('CustomTextModule.update_pos', 'align_x should be a string')
        return
    end
    if type(align_y) ~= "string" then
        LoggerModule.error('CustomTextModule.update_pos', 'align_y should be a string')
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error('CustomTextModule.update_pos', 'player_name should be a string or nil')
        return
    end
    
    if type(player_name) == "nil" then
        exCustomTextUpdatePos(index, x, y, align_x, align_y)
    elseif type(player_name) == "string" then
        exCustomTextUpdatePosForPlayer(player_name, index, x, y, align_x, align_y)
    else
        LoggerModule.error('CustomTextModule.update_pos', 'player_name type error:' .. type(player_name))
        return
    end
end

--- 更新自定义文本可见性
--- @param index number 文本索引
--- @param visibility boolean 是否可见
--- @param player_name PlayerEnum|nil 玩家名字, nil则针对所有玩家
CustomTextModule.update_visibility = function(index, visibility, player_name)
    if type(index) ~= "number" then
        LoggerModule.error('CustomTextModule.update_visibility', 'index should be a number')
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error('CustomTextModule.update_visibility', 'player_name should be a string or nil')
        return
    end
    local visibility_value = 0
    if visibility then
        visibility_value = 1
    end
    if type(player_name) == "nil" then
        exCustomTextUpdateVisibility(index, visibility)
    elseif type(player_name) == "string" then
        exCustomTextUpdateVisibilityForPlayer(player_name, index, visibility)
    else
        LoggerModule.error('CustomTextModule.update_visibility', 'player_name type error:' .. type(player_name))
        return
    end
end