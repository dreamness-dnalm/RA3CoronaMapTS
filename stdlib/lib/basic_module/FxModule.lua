FxModule = {}

-- TODO: test, package
--- 播放特效
--- @param fx_particle_system_template string 特效名字
--- @param x number 位置x
--- @param y number 位置y
--- @param z number 位置z
FxModule.play_fx_particle_system_template = function(fx_particle_system_template, x, y, z)
    if type(fx_particle_system_template) ~= "string" then
        LoggerModule.error("FxModule.play_fx_particle_system_template", "fx_particle_system_template must be a string")
        return
    end
    if type(x) ~= "number" then
        LoggerModule.error("FxModule.play_fx_particle_system_template", "x must be a number")
        return
    end
    if type(y) ~= "number" then
        LoggerModule.error("FxModule.play_fx_particle_system_template", "y must be a number")
        return
    end
    if z == nil then
        z = 0
    end
    if type(z) ~= "number" then
        LoggerModule.error("FxModule.play_fx_particle_system_template", "z must be a number")
        return
    end
    exFXShowFXTemplate(fx_particle_system_template, x, y, z)
end


-- TODO: test, package
--- 播放特效
--- @param fx_show_list string 特效名字
--- @param x number 位置x
--- @param y number 位置y
--- @param z number 位置z
FxModule.play_show_fx_list = function(fx_show_list, x, y, z)
    if type(fx_show_list) ~= "string" then
        LoggerModule.error("FxModule.play_show_fx_list", "fx_show_list must be a string")
        return
    end
    if type(x) ~= "number" then
        LoggerModule.error("FxModule.play_show_fx_list", "x must be a number")
        return
    end
    if type(y) ~= "number" then
        LoggerModule.error("FxModule.play_show_fx_list", "y must be a number")
        return
    end
    if z == nil then
        z = 0
    end
    if type(z) ~= "number" then
        LoggerModule.error("FxModule.play_show_fx_list", "z must be a number")
        return
    end
    exFXShowFXList(fx_show_list, x, y, z)
end