export namespace BuildModule {
    export function allow_build_building(player_name: PlayerEnum, is_allowed: boolean): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("BuildModule.allow_build_building", "player_name must be a string");
        }
        if (is_allowed) {
            ExecuteAction("PLAYER_ENABLE_BASE_CONSTRUCTION", player_name);
        } else {
            ExecuteAction("PLAYER_DISABLE_BASE_CONSTRUCTION", player_name);
        }
    }

    export function allow_build_unit(player_name: PlayerEnum, is_allow: boolean): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("BuildModule.allow_build_unit", "player_name must be a string");
        }
        if (is_allow) {
            ExecuteAction("PLAYER_ENABLE_UNIT_CONSTRUCTION", player_name);
        } else {
            ExecuteAction("PLAYER_DISABLE_UNIT_CONSTRUCTION", player_name);
        }
    }

    export function allow_build_a_unit(player_name: PlayerEnum, thing_name: ThingEnum, is_allow: boolean): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("BuildModule.allow_build_a_unit", "player_name must be a string");
        }
        if (type(thing_name) !== "string") {
            LoggerModule.error("BuildModule.allow_build_a_unit", "thing_name must be a string");
        }
        let is_allow_value = GameModule.to_ra3_boolean(is_allow);
        ExecuteAction("ALLOW_DISALLOW_ONE_BUILDING", player_name, thing_name, is_allow_value);
    }
}
