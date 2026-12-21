declare function setglobal(key: string, handler: function): void;
interface MousePosition {
    screen_pos_x: number; screen_pos_y: number;
    world_pos_x: number; world_pos_y: number; world_pos_z: number;
}
interface ScreenPoint { X: number; Y: number; }
interface WorldPoint { X: number; Y: number; Z: number; }

export namespace MouseModule {
    export let mouse_pos_table: Record<string, MousePosition> = {};

    export function enable_mouse_pos_event(player_name: string, is_enable: boolean): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("MouseModule.enable_mouse_pos_event", "player_name must be a string");
            return;
        }
        if (is_enable) {
            exEnableMousePosEvent(player_name);
        } else {
            exDisableMousePosEvent(player_name);
            MouseModule.mouse_pos_table[player_name] = nil;
        }
    }

    export function __register_mouse_pos_event_callback(func: function): void {
        if (type(func) !== "function") {
            LoggerModule.error("MouseModule.__register_mouse_pos_event_callback", "func must be a function");
            return;
        }
        setglobal("onUserMousePosEvent", func);
    }

    export function get_mouse_screen_pos(player_name: string): [number|nil, number|nil] {
        if (type(player_name) !== "string") {
            LoggerModule.error("MouseModule.get_mouse_screen_pos", "player_name must be a string");
            return [nil, nil];
        }
        const p = MouseModule.mouse_pos_table[player_name];
        if (p !== nil) { return [p.screen_pos_x, p.screen_pos_y]; }
        LoggerModule.error("MouseModule.get_mouse_screen_pos", "player_name: " + player_name + " is not in mouse_pos_table");
        return [nil, nil];
    }

    export function get_mouse_world_pos(player_name: string): [number|nil, number|nil, number|nil] {
        if (type(player_name) !== "string") {
            LoggerModule.error("MouseModule.get_mouse_world_pos", "player_name must be a string");
            return [nil, nil, nil];
        }
        const p = MouseModule.mouse_pos_table[player_name];
        if (p !== nil) { return [p.world_pos_x, p.world_pos_y, p.world_pos_z]; }
        LoggerModule.error("MouseModule.get_mouse_world_pos", "player_name: " + player_name + " is not in mouse_pos_table");
        return [nil, nil, nil];
    }

    function ra3ts_mouse_update(player: string, screen: ScreenPoint|nil, world: WorldPoint|nil): void {
        if (screen !== nil && world !== nil) {
            MouseModule.mouse_pos_table[player] = {
                screen_pos_x: screen.X, screen_pos_y: screen.Y,
                world_pos_x: world.X, world_pos_y: world.Y, world_pos_z: world.Z
            };
        } else {
            LoggerModule.error("MouseModule.__register_mouse_pos_event_callback", "missing mouse coordinates");
        }
    }
}
MouseModule.__register_mouse_pos_event_callback(ra3ts_mouse_update);
