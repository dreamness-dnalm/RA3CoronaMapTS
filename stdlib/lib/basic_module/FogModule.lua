--- FogModule.lua
--- Created by dreamness
--- DateTime: 9/15/2024 9:25 AM
---

FogModule = {}

--- 为玩家展开全图视野 (183) / (184)
--- @param player_name PlayerEnum | nil nil针对所有玩家
--- @param is_enable boolean 开启/关闭
FogModule.reveal_map = function(player_name, is_enable)
    if type(player_name) ~= "nil" and type(player_name) ~= 'string' then
        LoggerModule.error("FogModule.reveal_map", "player_name should be PlayerEnum or nil")
        return
    end

    if player_name == nil then
        for _, player_name in PlayerEnum do
            if is_enable then
                ExecuteAction("MAP_REVEAL_ALL_PERM", player_name)
            else
                ExecuteAction("MAP_REVEAL_ALL_UNDO_PERM", player_name)
            end
        end
    else
        if is_enable then
            ExecuteAction("MAP_REVEAL_ALL_PERM", player_name)
        else
            ExecuteAction("MAP_REVEAL_ALL_UNDO_PERM", player_name)
        end
    end
    LoggerModule.debug("FogModule.reveal_map", "end")
end

--- 判断单位是否在玩家的视野中  [23]
--- @param player_name PlayerEnum
--- @param unit_name_or_table string | SystemUnitTable
--- @return boolean
FogModule.is_unit_in_sight = function(player_name, unit_name_or_table)
    if type(player_name) ~= "string" then
        LoggerModule.error("FogModule.is_unit_in_sight", "player_name should be a string")
        return nil
    end

    if type(unit_name_or_table) ~= "string" and type(unit_name_or_table) ~= "table" then
        LoggerModule.error("FogModule.is_unit_in_sight", "unit_name_or_table should be a string or table")
        return nil
    end

    return GameModule.from_ra3_boolean(EvaluateCondition('NAMED_DISCOVERED', player_name, unit_name_or_table)) -- [23]
end

-- TODO: test
--- 为玩家揭示区域中的视野 (421)
--- @param player_name PlayerEnum | nil 针对所有玩家时传入nil
--- @param area_name string 区域名称
--- @param reveal_name string 揭示名称(用于取消揭示时使用)
FogModule.reveal_area = function(player_name, area_name, reveal_name)
    if type(player_name) ~= "string" then
        LoggerModule.error("FogModule.reveal_area", "player_name should be a string")
        return nil
    end
    if type(area_name) ~= "string" then
        LoggerModule.error("FogModule.reveal_area", "area_name should be a string")
        return nil
    end
    if type(reveal_name) ~= "string" then
        LoggerModule.error("FogModule.reveal_area", "reveal_name should be a string")
        return nil
    end

    if player_name == nil then
        player_name = '<All Players>'
    end
    ExecuteAction("MAP_REVEAL_PERMANENTLY_IN_TRIGGER", area_name, player_name, reveal_name)
end

--- 为玩家揭示路径点的视野 (218)
--- @param player_name PlayerEnum | nil 针对所有玩家时传入nil
--- @param waypoint_name string 路径点名称
--- @param radius number 半径
--- @param reveal_name string 揭示名称(用于取消揭示时使用)
FogModule.reveal_waypoint = function(player_name, waypoint_name, radius, reveal_name)
    if type(player_name) ~= "string" and type(player_name) ~= "nil" then
        LoggerModule.error("FogModule.reveal_waypoint", "player_name should be a string or nil")
        return nil
    end
    if type(waypoint_name) ~= "string" then
        LoggerModule.error("FogModule.reveal_waypoint", "waypoint_name should be a string")
        return nil
    end
    if type(radius) ~= "number" then
        LoggerModule.error("FogModule.reveal_waypoint", "radius should be a number")
        return nil
    end

    if player_name == nil then
        player_name = '<All Players>'
    end
    ExecuteAction("MAP_REVEAL_PERMANENTLY_AT_WAYPOINT", waypoint_name, radius, player_name, reveal_name)
end


-- TODO: test
--- 为玩家取消揭示视野 (219) / (422)
--- @param reveal_name string 揭示名称
FogModule.unreveal_area = function(reveal_name)
    if type(reveal_name) ~= "string" then
        LoggerModule.error("FogModule.unreveal_area", "reveal_name should be a string")
        return nil
    end
    ExecuteAction("MAP_UNDO_REVEAL_PERMANENTLY_IN_TRIGGER", reveal_name)
    ExecuteAction("MAP_UNDO_REVEAL_PERMANENTLY_AT_WAYPOINT", reveal_name)
end
