declare function getglobal(key: string): table;
declare function setglobal(key: string, value: table): void;
declare function error(message: string): void;
declare function tonumber(value: string): number|nil;
declare function dostring(command: string): any;

export namespace ConfigModule {
    export let __is_enabled: boolean = true;
    export function set_enabled(enabled: boolean): void {
        ConfigModule.__is_enabled = enabled;
    }

    function lookup(key: string, caller: string): string|nil {
        if (type(key) !== "string") {
            error(caller + " -> key must be a string, but " + type(key) + " given");
            return nil;
        }
        if (!ConfigModule.__is_enabled) {
            LoggerModule.warn(caller, "ConfigModule is not enabled");
            return nil;
        }
        const token = "MAP_CONFIG:" + key;
        const result = TextTranslate(token);
        if (result == token) {
            LoggerModule.warn(caller, "Config not found: " + token);
            return nil;
        }
        return result;
    }

    export function get(key: string, fallback?: any): any {
        return lookup(key, "ConfigModule.get_value") ?? fallback;
    }

    export function string(key: string, fallback?: string|nil): string|nil {
        if (fallback !== nil && type(fallback) !== "string") {
            error("ConfigModule.get_string -> default_value must be a string or nil");
        }
        return lookup(key, "ConfigModule.get_value") ?? fallback;
    }

    export function number(key: string, fallback?: number|nil): number|nil {
        if (fallback !== nil && type(fallback) !== "number") {
            error("ConfigModule.get_number -> default_value must be a number or nil");
        }
        const value = lookup(key, "ConfigModule.get_value");
        if (value !== nil) { return tonumber(value); }
        return fallback;
    }

    export function boolean(key: string, fallback?: boolean|nil): boolean|nil {
        if (fallback !== nil && type(fallback) !== "boolean") {
            error("ConfigModule.get_boolean -> default_value must be a boolean or nil");
        }
        const value = lookup(key, "ConfigModule.get_value");
        if (value == "true") { return true; }
        if (value == "false") { return false; }
        if (value !== nil) { error("ConfigModule.get_boolean -> Config not found: " + key); }
        return fallback;
    }

    // Only for expressions authored by the map developer.
    export function eval(key: string, fallback?: any): any {
        const value = lookup(key, "ConfigModule.execute");
        if (value !== nil) {
            const command = "return " + value;
            LoggerModule.info("ConfigModule.execute", "cmd: " + command);
            return dostring(command);
        }
        return fallback;
    }
}
setglobal("config", getglobal("ConfigModule"));
