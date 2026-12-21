CustomButtonModule = {}

CustomButtonModule._meta = {
    auto_index = 1
}

--- 获取一个自动的按钮id
--- @return number
CustomButtonModule.get_auto_button_id = function()
    CustomButtonModule._meta.auto_index = CustomButtonModule._meta.auto_index + 1
    return CustomButtonModule._meta.auto_index
end

--- 创建自定义按钮
--- @param index number 按钮index
--- @param texture_name string 按钮贴图名字
--- @param desc string 按钮描述
--- @param x number 按钮x坐标
--- @param y number 按钮y坐标
--- @param group_index number 按钮组index
--- @param align_x string 按钮对齐方式
--- @param align_y string 按钮对齐方式
--- @param player_name PlayerEnum|nil 玩家名字, nil则针对所有玩家
--- @return number 按钮id, 如果失败, 返回0
CustomButtonModule.create = function(index, texture_name, desc, x, y, group_index, align_x, align_y, player_name)
    if type(index) ~= "number" then
        LoggerModule.error('CustomButtonModule.create', 'index should be a number')
        return
    end
    if type(texture_name) ~= "string" then
        LoggerModule.error('CustomButtonModule.create', 'texture_name should be a string')
        return
    end
    if type(desc) ~= "string" then
        LoggerModule.error('CustomButtonModule.create', 'desc should be a string')
        return
    end
    if type(x) ~= "number" then
        LoggerModule.error('CustomButtonModule.create', 'x should be a number')
        return
    end
    if type(y) ~= "number" then
        LoggerModule.error('CustomButtonModule.create', 'y should be a number')
        return
    end
    if type(group_index) ~= "number" and type(group_index) ~= "nil" then
        LoggerModule.error('CustomButtonModule.create', 'group_index should be a number, but got ' .. type(group_index))
        return
    end
    if type(align_x) ~= "string" then
        LoggerModule.error('CustomButtonModule.create', 'align_x should be a string')
        return
    end
    if type(align_y) ~= "string" then
        LoggerModule.error('CustomButtonModule.create', 'align_y should be a string')
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error('CustomButtonModule.create', 'player_name should be a string or nil')
        return
    end

    local config = {
        Index = index,
        TextureName = texture_name,
        Desc = desc,
        X = x,
        Y = y,
        GroupIndex = group_index,
        AlignX = align_x,
        AlignY = align_y,
    }

    if type(player_name) == "string" then
        local button_id = exCreateCustomButtonForPlayer(player_name, config)
        if button_id == 0 then
            LoggerModule.error('CustomButtonModule.create', 'create custom button failed')
            return nil
        end
        return button_id
    elseif type(player_name) == "nil" then
        local button_id = exCreateCustomButton(config)
        if button_id == 0 then
            LoggerModule.error('CustomButtonModule.create', 'create custom button failed')
            return nil
        end
        return button_id
    else
        LoggerModule.error('CustomButtonModule.create', 'player_name type error:' .. type(player_name))
        return nil
    end
end


--- 删除自定义按钮
--- @param index number 按钮index
CustomButtonModule.remove = function(index)
    if type(index) ~= "number" then
        LoggerModule.error('CustomButtonModule.remove', 'index should be a number')
        return
    end
    exCustomBtnRemove(index)
end

--- 设置自定义按钮高亮
--- @param index number 按钮index
--- @param enable boolean 是否高亮
--- @param player_name PlayerEnum|nil 玩家名字, nil则针对所有玩家
CustomButtonModule.set_enable_highlight = function(index, enable, player_name)
    if type(index) ~= "number" then
        LoggerModule.error('CustomButtonModule.set_enable_highlight', 'index should be a number')
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error('CustomButtonModule.set_enable_highlight', 'player_name should be a string or nil')
        return
    end
    local enable_value = 0
    if enable then
        enable_value = 1
    end
    if type(player_name) == "string" then
        exCustomBtnToggleHighLightForPlayer(player_name, index, enable_value)
    elseif type(player_name) == "nil" then
        exCustomBtnToggleHighLight(index, enable_value)
    else
        LoggerModule.error('CustomButtonModule.set_enable_highlight', 'player_name type error:' .. type(player_name))
        return
    end
end


--- 设置自定义按钮时间覆盖层值
--- @param index number 按钮index
--- @param value number 时间覆盖层值, 0-99
--- @param player_name PlayerEnum|nil 玩家名字, nil则针对所有玩家
CustomButtonModule.set_timer_overlay_value = function(index, value, player_name)
    if type(index) ~= "number" then
        LoggerModule.error('CustomButtonModule.set_timer_overlay_value', 'index should be a number')
        return
    end
    if type(value) ~= "number" then
        LoggerModule.error('CustomButtonModule.set_timer_overlay_value', 'value should be a number')
        return
    end
    if value < 0 or value > 99 then
        LoggerModule.error('CustomButtonModule.set_timer_overlay_value', 'value should be between 0 and 99')
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error('CustomButtonModule.set_timer_overlay_value', 'player_name should be a string or nil')
        return
    end
    if type(player_name) == "nil" then
        exCustomBtnSetTimerOverlayValue(index, value)
    elseif type(player_name) == "string" then
        exCustomBtnSetTimerOverlayValueForPlayer(player_name, index, value)
    else
        LoggerModule.error('CustomButtonModule.set_timer_overlay_value', 'player_name type error:' .. type(player_name))
        return
    end
end


--- 设置自定义按钮时间覆盖层可见性
--- @param index number 按钮index
--- @param visibility boolean 是否可见
--- @param player_name PlayerEnum|nil 玩家名字, nil则针对所有玩家
CustomButtonModule.set_timer_overlay_visibility = function(index, visibility, player_name)
    if type(index) ~= "number" then
        LoggerModule.error('CustomButtonModule.set_timer_overlay_visibility', 'index should be a number')
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error('CustomButtonModule.set_timer_overlay_visibility', 'player_name should be a string or nil')
        return
    end
    local visibility_value = 0
    if visibility then
        visibility_value = 1
    end
    if type(player_name) == "nil" then
        exCustomBtnSetTimerOverlayVisibility(index, visibility_value)
    elseif type(player_name) == "string" then
        exCustomBtnSetTimerOverlayVisibilityForPlayer(player_name, index, visibility_value)
    else
        LoggerModule.error('CustomButtonModule.set_timer_overlay_visibility', 'player_name type error:' .. type(player_name))
        return
    end
end


--- 设置自定义按钮血条值
--- @param index number 按钮index
--- @param value number 血条值, 0-100
--- @param player_name PlayerEnum|nil 玩家名字, nil则针对所有玩家
CustomButtonModule.set_health_bar_value = function(index, value, player_name)
    if type(index) ~= "number" then
        LoggerModule.error('CustomButtonModule.set_health_bar_value', 'index should be a number')
        return
    end
    if type(value) ~= "number" then
        LoggerModule.error('CustomButtonModule.set_health_bar_value', 'value should be a number')
        return
    end
    if value < 0 or value > 100 then
        LoggerModule.error('CustomButtonModule.set_health_bar_value', 'value should be between 0 and 100')
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error('CustomButtonModule.set_health_bar_value', 'player_name should be a string or nil')
        return
    end
    if type(player_name) == "nil" then
        exCustomBtnSetHealthBarValue(index, value)
    elseif type(player_name) == "string" then
        exCustomBtnSetHealthBarValueForPlayer(player_name, index, value)
    else
        LoggerModule.error('CustomButtonModule.set_health_bar_value', 'player_name type error:' .. type(player_name))
        return
    end
end


--- 设置自定义按钮血条可见性
--- @param index number 按钮index
--- @param visibility boolean 是否可见
--- @param player_name PlayerEnum|nil 玩家名字, nil则针对所有玩家
CustomButtonModule.set_health_bar_visibility = function(index, visibility, player_name)
    if type(index) ~= "number" then
        LoggerModule.error('CustomButtonModule.set_health_bar_visibility', 'index should be a number')
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error('CustomButtonModule.set_health_bar_visibility', 'player_name should be a string or nil')
        return
    end
    local visibility_value = 0
    if visibility then
        visibility_value = 1
    end
    if type(player_name) == "nil" then
        exCustomBtnSetHealthBarVisibility(index, visibility_value)
    elseif type(player_name) == "string" then
        exCustomBtnSetHealthBarVisibilityForPlayer(player_name, index, visibility_value)
    else
        LoggerModule.error('CustomButtonModule.set_health_bar_visibility', 'player_name type error:' .. type(player_name))
        return
    end
end

--- 设置自定义按钮可见性
--- @param index number 按钮index
--- @param visibility boolean 是否可见
--- @param player_name PlayerEnum|nil 玩家名字, nil则针对所有玩家
CustomButtonModule.set_visibility = function(index, visibility, player_name)
    if type(index) ~= "number" then
        LoggerModule.error('CustomButtonModule.set_visibility', 'index should be a number')
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error('CustomButtonModule.set_visibility', 'player_name should be a string or nil')
        return
    end
    local visibility_value = 0
    if visibility then
        visibility_value = 1
    end
    if type(player_name) == "nil" then
        exCustomBtnSetVisibility(index, visibility_value)
    elseif type(player_name) == "string" then
        exCustomBtnSetVisibilityForPlayer(player_name, index, visibility_value)
    else
        LoggerModule.error('CustomButtonModule.set_visibility', 'player_name type error:' .. type(player_name))
        return
    end
end


--- 设置自定义按钮选中态
--- @param index number 按钮index
--- @param selected boolean 是否选中
--- @param player_name PlayerEnum|nil 玩家名字, nil则针对所有玩家
CustomButtonModule.set_selected = function(index, selected, player_name)
    if type(index) ~= "number" then
        LoggerModule.error('CustomButtonModule.set_selected', 'index should be a number')
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error('CustomButtonModule.set_selected', 'player_name should be a string or nil')
        return
    end
    local selected_value = 0
    if selected then
        selected_value = 1
    end
    if type(player_name) == "nil" then
        exCustomBtnSetSelected(index, selected_value)
    elseif type(player_name) == "string" then
        exCustomBtnSetSelectedForPlayer(player_name, index, selected_value)
    else
        LoggerModule.error('CustomButtonModule.set_selected', 'player_name type error:' .. type(player_name))
        return
    end
end


--- 设置自定义按钮可用性
--- @param index number 按钮index
--- @param enable boolean 是否可用
--- @param player_name PlayerEnum|nil 玩家名字, nil则针对所有玩家
CustomButtonModule.set_enable = function(index, enable, player_name)
    if type(index) ~= "number" then
        LoggerModule.error('CustomButtonModule.set_enable', 'index should be a number')
        return
    end
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error('CustomButtonModule.set_enable', 'player_name should be a string or nil')
        return
    end

    local enable_value = 0
    if enable then
        enable_value = 1
    end
    if type(player_name) == "nil" then
        exCustomBtnSetEnable(index, enable_value)
    elseif type(player_name) == "string" then
        exCustomBtnSetEnableForPlayer(player_name, index, enable_value)
    else
        LoggerModule.error('CustomButtonModule.set_enable', 'player_name type error:' .. type(player_name))
        return
    end
end


--- 注册自定义按钮点击事件
--- @param func function 回调函数(player_name, index, is_left_mouse_down(boolean))
CustomButtonModule.register_click_event = function(func)
    if type(func) ~= "function" and func ~= nil then
        LoggerModule.error('CustomButtonModule.register_click_event', 'func should be a function or nil')
        return
    end
    if func == nil then
        globals().onCustomBtnClickEvent = nil
    else
        globals().onCustomBtnClickEvent = function(player_name, index, left_mouse_down)
            local is_left_mouse_down = false
            if left_mouse_down == 1 then
                is_left_mouse_down = true
            end
            %func(player_name, index, is_left_mouse_down)
        end
    end
end


-- 自定义按钮点击事件函数 新增鼠标左键是否按下的参数isLeftMouse  1表示鼠标左键按下了，0表示鼠标左键没有按下
-- function onCustomBtnClickEvent(playerName, index, leftMouseDown)
  
-- end
