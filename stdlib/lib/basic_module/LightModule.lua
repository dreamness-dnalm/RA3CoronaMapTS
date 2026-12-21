LightModule = {}

-- TODO: test, package
--- 设置光源颜色
--- @param light_index number 光源索引 0: 主光源, 1: 补光1, 2: 补光2
--- @param color Color 颜色
LightModule.set_light_color = function(light_index, color)
    if type(light_index) ~= "number" then
        LoggerModule.error("LightModule.set_light_color", "light_index must be a number")
        return
    end
    if type(color) ~= "table" then
        LoggerModule.error("LightModule.set_light_color", "color must be a table")
        return
    end
    if light_index == 0 then
        exLightSetMainLightColor(color.r, color.g, color.b)
    elseif light_index == 1 then
        exLightSetAccent1Color(color.r, color.g, color.b)
    elseif light_index == 2 then
        exLightSetAccent2Color(color.r, color.g, color.b)
    else
        LoggerModule.error("LightModule.set_light_color", "light_index must be 0, 1 or 2")
        return
    end
end

-- TODO: test, package
--- 设置光源方向
--- @param light_index number 光源索引 0: 主光源, 1: 补光1, 2: 补光2
--- @param direction Vector 方向
LightModule.set_light_direction = function(light_index, direction)
    if type(light_index) ~= "number" then
        LoggerModule.error("LightModule.set_light_direction", "light_index must be a number")
        return
    end
    if type(direction) ~= "table" then
        LoggerModule.error("LightModule.set_light_direction", "direction must be a table")
        return
    end
    if light_index == 0 then
        exLightSetMainLightDirection(direction.x, direction.y, direction.z)
    elseif light_index == 1 then
        exLightSetAccent1Direction(direction.x, direction.y, direction.z)
    elseif light_index == 2 then
        exLightSetAccent2Direction(direction.x, direction.y, direction.z)
    else
        LoggerModule.error("LightModule.set_light_direction", "light_index must be 0, 1 or 2")
        return
    end
end