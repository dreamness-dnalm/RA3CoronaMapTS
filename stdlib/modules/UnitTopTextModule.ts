export namespace UnitTopTextModule {
    export function set_or_update(object_id: number, content: string, z_offset: number, color: number, player_name_list: string|string[]|nil): void {
        if (type(object_id) !== "number") {
            LoggerModule.error("UnitTopTextModule.set_or_update", "object_id is not a number, object_id=" + tostring(object_id));
            return;
        }
        if (type(content) !== "string") {
            LoggerModule.error("UnitTopTextModule.set_or_update", "content is not a string, content=" + tostring(content));
            return;
        }
        if (type(z_offset) !== "number") {
            LoggerModule.error("UnitTopTextModule.set_or_update", "z is not a number, z=" + tostring(z_offset));
            return;
        }
        if (type(color) !== "number") {
            LoggerModule.error("UnitTopTextModule.set_or_update", "color is not a number, color=" + tostring(color));
            return;
        }
        if (player_name_list == nil) {
            exObjectShowTextAtTop(object_id, content, z_offset, color);
            exObjectUpdateTextAtTop(object_id, content, z_offset, color);
        } else if (type(player_name_list) == "table") {
            for (const player_name of player_name_list) {
                if (type(player_name) !== "string") {
                    LoggerModule.warn("UnitTopTextModule.set_or_update", "player_name_list element type error:" + type(player_name));
                } else {
                    exObjectShowTextAtTopForPlayer(player_name, object_id, content, z_offset, color);
                    exObjectUpdateTextAtTopForPlayer(player_name, object_id, content, z_offset, color);
                }
            }
        } else if (type(player_name_list) == "string") {
            exObjectShowTextAtTopForPlayer(player_name_list, object_id, content, z_offset, color);
            exObjectUpdateTextAtTopForPlayer(player_name_list, object_id, content, z_offset, color);
        }
    }

    export function show_float_int_number(object_id: number, value: number): void {
        if (type(object_id) !== "number") {
            LoggerModule.error("UnitTopTextModule.show_float_int_number", "object_id is not a number, object_id=" + tostring(object_id));
            return;
        }
        if (type(value) !== "number") {
            LoggerModule.error("UnitTopTextModule.show_float_int_number", "value is not a number, value=" + tostring(value));
            return;
        }
        exShowFloatingIntAtObject(object_id, value);
    }
}
