--- UI模块
UIModule = {}

--- 设置右下角技能ui是否可见
--- @param visible boolean 是否可见
UIModule.set_skill_ui_visible = function(visible)
    if visible then
        exAptShowObjectDetailsArea()
    else
        exAptHideObjectDetailsArea()
    end
end

--- 设置左下角协议按钮是否可见
UIModule.set_protocol_button_visible = function(visible)
    if visible then
        exAptShowPlayerTechButton()
    else
        exAptHidePlayerTechButton()
    end
end

--- 启用/禁用玩家输入(鼠标/键盘) (84) / (83)
--- 慎用, esc也不能用了
--- @param enable boolean
UIModule.enable_input = function(enable)
    if enable then
        ExecuteAction("ENABLE_INPUT") -- (84)
    else
        ExecuteAction("DISABLE_INPUT") -- (83)
    end
end

--- 显示单位介绍 (561)
--- @param thing ThingEnum
UIModule.show_unit_intro = function(thing)
    ExecuteAction("SHOW_UNIT_INTRO", thing) -- (561)
end

--- 启用/禁用 协作命令面板 (522)
--- 面板会变灰, 但是不会消失
--- @param enable boolean
UIModule.enable_coop_command_panel = function(enable)
    ExecuteAction("SET_COOP_AI_COMMAND_UI_ENABLED", GameModule.to_ra3_boolean(enable)) -- (522)
end

--- 设置所有ui是否可见 (264) / (263)
--- @param visible boolean
UIModule.set_all_ui_visible = function(visible)
    if visible then
        ExecuteAction("SHOW_UI") -- (264)
    else
        ExecuteAction("HIDE_UI")    -- (263)
    end
end

--- 右上角ui只保留小地图
--- @param player_name_list PlayerEnum|PlayerEnum[]|nil 玩家名字列表, nil则针对所有玩家
UIModule.hide_top_right_ui_components = function(player_name_list)
    if player_name_list == nil then
        exHideTopRightUIComponents()
    elseif type(player_name_list) == 'table' then
        for i = 1, getn(player_name_list) do
            if type(player_name_list[i]) ~= 'string' then
                LoggerModule.warn('UIModule.hide_top_right_ui_components', 'player_name_list element type error:' .. type(player_name_list[i]))
            else
                exHideTopRightUIComponentsForPlayer(player_name_list[i])
            end
        end
    elseif type(player_name_list) == 'string' then
        exHideTopRightUIComponentsForPlayer(player_name_list)
    else
        LoggerModule.error('UIModule.hide_top_right_ui_components', 'player_name_list type error:' .. type(player_name_list))
    end
end