ConfigModule = {}

ConfigModule.__is_enabled = true

config = ConfigModule

--- 设置是否启用配置模块
--- @param is_enabled boolean
--- @return nil
ConfigModule.set_enabled = function(is_enabled)
    ConfigModule.__is_enabled = is_enabled
end

--- 获取配置, 通用
--- @param key string
--- @param default_value any
--- @return any
ConfigModule.get = function(key, default_value)
    if type(key) ~= "string" then
        error("ConfigModule.get_value -> key must be a string, but " .. type(key) .. " given")
    end

    if not ConfigModule.__is_enabled then
        LoggerModule.warn("ConfigModule.get_value", "ConfigModule is not enabled")
        return default_value
    end

    local _k = 'MAP_CONFIG:' .. key
    local _v = TextTranslate(_k)
    if _v == _k then
        LoggerModule.warn("ConfigModule.get_value", "Config not found: " .. _k)
        return default_value
    end
    return _v
end

--- 获取配置, 字符串
--- @param key string
--- @param default_value string|nil
--- @return string
ConfigModule.string = function(key, default_value) 
    if type(default_value) ~= "string" and default_value ~= nil then
        error("ConfigModule.get_string -> default_value must be a string or nil, but " .. type(default_value) .. " given")
    end
    return ConfigModule.get(key, default_value)
end


--- 获取配置, 数字
--- @param key string
--- @param default_value number|nil
--- @return number
ConfigModule.number = function(key, default_value) 
    if type(default_value) ~= "number" and default_value ~= nil then
        error("ConfigModule.get_number -> default_value must be a number or nil, but " .. type(default_value) .. " given")
    end
    return tonumber(ConfigModule.get(key, default_value))
end


--- 获取配置, 布尔值
--- @param key string
--- @param default_value boolean|nil
--- @return boolean
ConfigModule.boolean = function(key, default_value) 
    if tag(default_value) ~= 6 and default_value ~= nil then
        error("ConfigModule.get_boolean -> default_value must be a boolean(6) or nil, but tag: " .. tag(default_value) .. " given")
    end
    local _v = ConfigModule.get(key, default_value)
    if _v == "true" or _v == true then
        return true
    elseif _v == "false" or _v == false then
        return false
    elseif _v == nil then
        return nil
    else
        error("ConfigModule.get_boolean -> Config not found: " .. key)
    end
end

--- 执行并获取结果
--- @param key string
--- @param default_value any
--- @return any
ConfigModule.eval = function(key, default_value) 
    if type(key) ~= "string" then
        error("ConfigModule.execute -> key must be a string, but " .. type(key) .. " given")
    end

    if not ConfigModule.__is_enabled then
        LoggerModule.warn("ConfigModule.execute", "ConfigModule is not enabled")
        return default_value
    end
    
    local _k = 'MAP_CONFIG:' .. key
    local _cmd = TextTranslate(_k)
    if _cmd == _k then
        LoggerModule.warn("ConfigModule.execute", "Config not found: " .. _k)
        return default_value
    end
    _cmd = 'return ' .. _cmd
    LoggerModule.info("ConfigModule.execute", "cmd: " .. _cmd)
    return dostring(_cmd)
end
