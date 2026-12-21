export namespace FogModule {
    export function reveal_map(player_name: PlayerEnum|nil, is_enable: boolean): void {
        if (type(player_name) !== "nil" && type(player_name) !== "string") {
            LoggerModule.error("FogModule.reveal_map", "player_name should be PlayerEnum or nil");
            return;
        }
        if (player_name == nil) {
            for (const key in PlayerEnum) {
                if (is_enable) {
                    ExecuteAction("MAP_REVEAL_ALL_PERM", PlayerEnum[key]);
                } else {
                    ExecuteAction("MAP_REVEAL_ALL_UNDO_PERM", PlayerEnum[key]);
                }
            }
        } else {
            if (is_enable) {
                ExecuteAction("MAP_REVEAL_ALL_PERM", player_name);
            } else {
                ExecuteAction("MAP_REVEAL_ALL_UNDO_PERM", player_name);
            }
        }
        LoggerModule.debug("FogModule.reveal_map", "end");
    }

    export function is_unit_in_sight(player_name: PlayerEnum, unit_name_or_table: SystemUnitTable|string): number|nil {
        if (type(player_name) !== "string") {
            LoggerModule.error("FogModule.is_unit_in_sight", "player_name should be a string");
            return nil;
        }
        if (type(unit_name_or_table) !== "string" && type(unit_name_or_table) !== "table") {
            LoggerModule.error("FogModule.is_unit_in_sight", "unit_name_or_table should be a string or table");
            return nil;
        }
        return GameModule.from_ra3_boolean(EvaluateCondition("NAMED_DISCOVERED", player_name, unit_name_or_table));
    }

    export function reveal_area(player_name: PlayerEnum, area_name: string, reveal_name: string): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("FogModule.reveal_area", "player_name should be a string");
            return;
        }
        if (type(area_name) !== "string") {
            LoggerModule.error("FogModule.reveal_area", "area_name should be a string");
            return;
        }
        if (type(reveal_name) !== "string") {
            LoggerModule.error("FogModule.reveal_area", "reveal_name should be a string");
            return;
        }
        ExecuteAction("MAP_REVEAL_PERMANENTLY_IN_TRIGGER", area_name, player_name, reveal_name);
    }

    export function reveal_waypoint(player_name: PlayerEnum|nil, waypoint_name: string, radius: number, reveal_name: string): void {
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error("FogModule.reveal_waypoint", "player_name should be a string or nil");
            return;
        }
        if (type(waypoint_name) !== "string") {
            LoggerModule.error("FogModule.reveal_waypoint", "waypoint_name should be a string");
            return;
        }
        if (type(radius) !== "number") {
            LoggerModule.error("FogModule.reveal_waypoint", "radius should be a number");
            return;
        }
        ExecuteAction("MAP_REVEAL_PERMANENTLY_AT_WAYPOINT", waypoint_name, radius, player_name ?? "<All Players>", reveal_name);
    }

    export function unreveal_area(reveal_name: string): void {
        if (type(reveal_name) !== "string") {
            LoggerModule.error("FogModule.unreveal_area", "reveal_name should be a string");
            return;
        }
        ExecuteAction("MAP_UNDO_REVEAL_PERMANENTLY_IN_TRIGGER", reveal_name);
        ExecuteAction("MAP_UNDO_REVEAL_PERMANENTLY_AT_WAYPOINT", reveal_name);
    }
}
