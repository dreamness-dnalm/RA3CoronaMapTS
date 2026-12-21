declare function strlen(key: string): number;
interface EventRegistry {
    keyboard_command_code_index: number;
    keyboard_funcs: Record<number, function>;
    keyboard_callback_func_register_flag?: number;
    unit_die_funcs: Record<string, function>;
    unit_die_callback_func_register_flag?: number;
    unit_top_button_click_funcs: Record<string, function>;
    top_button_click_funcs: Record<string, function>;
    mission_hotspot_funcs: Record<string, function>;
    mission_hotspot_callback_func_register_flag?: number;
    unit_create_funcs: Record<string, function>;
    unit_create_callback_func_register_flag?: number;
}

export namespace EventHelper {
    export let _meta: EventRegistry = {
        keyboard_command_code_index: 0, keyboard_funcs: {},
        unit_die_funcs: {}, unit_top_button_click_funcs: {},
        top_button_click_funcs: {}, mission_hotspot_funcs: {}, unit_create_funcs: {}
    };

    function onKey(player: string, code: number, x: number, y: number, z: number): void {
        const registry = EventHelper._meta;
        const handler = registry.keyboard_funcs[code];
        if (handler !== nil) { handler(player, code, x, y, z); }
    }

    export function register_hot_key(key: string, assist: string|nil, callback: function|nil): void {
        if (type(key) !== "string" || strlen(key) == 0) {
            LoggerModule.error("EventHelper.register_hot_key", "key_code_hex must be a string and length > 0");
            return;
        }
        const modifier = assist ?? "0";
        if (type(modifier) !== "string" || strlen(modifier) == 0) {
            LoggerModule.error("EventHelper.register_hot_key", "assist_key_code_hex must be a string and length > 0");
            return;
        }
        if (callback !== nil && type(callback) !== "function") {
            LoggerModule.error("EventHelper.register_hot_key", "callback_func must be a function");
            return;
        }
        const registry = EventHelper._meta;
        registry.keyboard_command_code_index++;
        const code = registry.keyboard_command_code_index;
        KeyboardModule.register_hot_key(key, modifier, code);
        const handlers = registry.keyboard_funcs;
        handlers[code] = callback;
        if (!registry.keyboard_callback_func_register_flag) {
            KeyboardModule.register_hot_key_listener(onKey);
            registry.keyboard_callback_func_register_flag = 1;
        }
    }

    function onDeath(id: number, attacker: number|nil, instance: number, attackerInstance: number|nil, player: string): void {
        const registry = EventHelper._meta;
        const dying = UnitHelper.get_unit_from_id(id);
        const killer = attacker !== nil ? UnitHelper.get_unit_from_id(attacker) : nil;
        const handler = registry.unit_die_funcs[tostring(instance)];
        if (handler !== nil) { handler(dying, killer); }
    }

    function onCreate(id: number, instance: number, player: string): void {
        const registry = EventHelper._meta;
        const unit = UnitHelper.get_unit_from_id(id);
        const handler = registry.unit_create_funcs[tostring(instance)];
        if (handler !== nil) { handler(unit); }
    }

    function onUnitButton(player: string, id: number): void {
        const registry = EventHelper._meta;
        const unit = UnitHelper.get_unit_from_id(id);
        const handler = registry.unit_top_button_click_funcs[tostring(id)];
        if (handler !== nil) { handler(player, unit); }
    }

    function onTopButton(player: string, index: number, shift: number|nil): void {
        const registry = EventHelper._meta;
        const handler = registry.top_button_click_funcs[tostring(index)];
        if (handler !== nil) { handler(player, shift); }
    }

    function pollHotspots(): void {
        const registry = EventHelper._meta;
        const handlers = registry.mission_hotspot_funcs;
        for (const key in handlers) {
            const handler = handlers[key];
            if (handler !== nil && MissionHotSpotModule.is_active(key)) {
                handler(key);
                handlers[key] = nil;
            }
        }
    }

    export function register_unit_die_event(thing: ThingEnum, callback: function|nil): void {
        if (type(thing) !== "string") {
            LoggerModule.error("EventHelper.register_unit_die_event", "thing must be a string");
            return;
        }
        if (callback !== nil && type(callback) !== "function") {
            LoggerModule.error("EventHelper.register_unit_die_event", "callback_func must be a function");
            return;
        }
        const registry = EventHelper._meta;
        const handlers = registry.unit_die_funcs;
        handlers[tostring(GameModule.get_string_fast_hash(thing))] = callback;
        UnitHealthModule.register_unit_die_event(thing);
        if (!registry.unit_die_callback_func_register_flag) {
            UnitHealthModule.register_die_event_callback(onDeath);
            registry.unit_die_callback_func_register_flag = 1;
        }
    }

    export function register_unit_create_event(thing: ThingEnum, callback: function|nil): void {
        if (type(thing) !== "string") {
            LoggerModule.error("EventHelper.register_unit_create_event", "thing must be a string");
            return;
        }
        if (callback !== nil && type(callback) !== "function") {
            LoggerModule.error("EventHelper.register_unit_create_event", "callback_func must be a function");
            return;
        }
        const registry = EventHelper._meta;
        const handlers = registry.unit_create_funcs;
        handlers[tostring(GameModule.get_string_fast_hash(thing))] = callback;
        UnitModule.register_create_event(thing);
        if (!registry.unit_create_callback_func_register_flag) {
            UnitModule.register_create_event_callback(onCreate);
            registry.unit_create_callback_func_register_flag = 1;
        }
    }

    export function register_unit_top_button_click_event(unit: Unit, callback: function|nil): void {
        if (type(unit) !== "table") {
            LoggerModule.error("EventHelper.register_unit_top_button_click_event", "unit must be a table");
            return;
        }
        if (callback !== nil && type(callback) !== "function") {
            LoggerModule.error("EventHelper.register_unit_top_button_click_event", "callback_func must be a function");
            return;
        }
        const registry = EventHelper._meta;
        const handlers = registry.unit_top_button_click_funcs;
        handlers[tostring(unit.id)] = callback;
        UnitTopButtonModule.register_button_click_callback(onUnitButton);
    }

    export function register_top_button_click_event(pos_index: number, callback: function|nil): void {
        if (type(pos_index) !== "number") {
            LoggerModule.error("EventHelper.register_top_button_click_event", "pos_index must be a number");
            return;
        }
        if (pos_index < 1 || pos_index > 6) {
            LoggerModule.error("EventHelper.register_top_button_click_event", "pos_index must be in [1, 6]");
            return;
        }
        if (callback !== nil && type(callback) !== "function") {
            LoggerModule.error("EventHelper.register_top_button_click_event", "callback_func must be a function");
            return;
        }
        const registry = EventHelper._meta;
        const handlers = registry.top_button_click_funcs;
        handlers[tostring(pos_index)] = callback;
        TopButtonModule.register_button_click_callback(onTopButton);
    }

    export function register_mission_hotspot_event(hotspot_id: string, callback: function|nil): void {
        if (type(hotspot_id) !== "string") {
            LoggerModule.error("EventHelper.register_mission_hotspot_event", "hotspot_id must be a string");
            return;
        }
        if (callback !== nil && type(callback) !== "function") {
            LoggerModule.error("EventHelper.register_mission_hotspot_event", "callback_func must be a function");
            return;
        }
        const registry = EventHelper._meta;
        const handlers = registry.mission_hotspot_funcs;
        handlers[hotspot_id] = callback;
        if (!registry.mission_hotspot_callback_func_register_flag) {
            SchedulerModule.call_every_x_frame(pollHotspots, 1, nil, nil);
            registry.mission_hotspot_callback_func_register_flag = 1;
        }
    }

    export function register_mouse_position_event(player_name: PlayerEnum, is_enable: boolean): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("EventHelper.register_mouse_position_event", "player_name must be a string");
            return;
        }
        MouseModule.enable_mouse_pos_event(player_name, is_enable);
    }
}
