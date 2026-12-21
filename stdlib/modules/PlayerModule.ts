declare function getglobal(key: string): function|nil;
export namespace PlayerModule {
    export function get_player_name(player_str_or_unit_table: SystemUnitTable|PlayerEnum|PlayerStrEnum): PlayerEnum {
        return ObjectPlayerScriptName(player_str_or_unit_table);
    }

    export function get_player_cnt(): number|nil {
        for (let i = 1; i <= 20; i++) {
            if (EvaluateCondition("COMPARE_NUM_PLAYERS_IN_GAME", "==", i)) {
                return i;
            }
        }
        return nil;
    }

    export function get_player_faction(player_name: PlayerEnum): FactionEnum|nil {
        LoggerModule.debug("PlayerModule.get_player_faction", "player_name: " + tostring(player_name));
        if (type(player_name) !== "string") {
            LoggerModule.error("PlayerModule.get_player_faction", "player_name must be a string");
            return nil;
        }
        if (EvaluateCondition("PLAYER_HAS_PLAYER_TECH", player_name, "PlayerTech_Allied")) {
            return FactionEnum.ALLIED;
        } else if (EvaluateCondition("PLAYER_HAS_PLAYER_TECH", player_name, "PlayerTech_Soviet")) {
            return FactionEnum.SOVIET;
        } else if (EvaluateCondition("PLAYER_HAS_PLAYER_TECH", player_name, "PlayerTech_Japan")) {
            return FactionEnum.JAPAN;
        } else if (EvaluateCondition("PLAYER_HAS_PLAYER_TECH", player_name, "PlayerTech_Celestial")) {
            return FactionEnum.CELESTIAL;
        }
        return nil;
    }

    export function set_player_protocol_tech_faction(player_name: PlayerEnum, faction_name: FactionEnum): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("PlayerModule.set_player_protocol_tech_faction", "player_name must be a string");
        }
        if (type(faction_name) !== "string") {
            LoggerModule.error("PlayerModule.set_player_protocol_tech_faction", "faction_name must be a string");
        }
        ProtocolModule.set_player_protocol_tech_faction(player_name, faction_name);
    }

    export function kill_player_everything(player_name: PlayerEnum): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("PlayerModule.kill_player_everything", "player_name must be a string");
            return;
        }
        ExecuteAction("PLAYER_KILL", player_name);
    }

    export function sell_player_everything(player_name: PlayerEnum): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("PlayerModule.sell_player_everything", "player_name must be a string");
            return;
        }
        ExecuteAction("PLAYER_SELL_EVERYTHING", player_name);
    }

    export function enable_cooperate_operation_with_other_player(controller_player_name: string, unit_owner_player_name: string, is_enable: boolean): void {
        if (type(controller_player_name) !== "string") {
            LoggerModule.error("PlayerModule.enable_cooperate_operation_with_other_player", "controller_player_name must be a string");
            return;
        }
        if (type(unit_owner_player_name) !== "string") {
            LoggerModule.error("PlayerModule.enable_cooperate_operation_with_other_player", "unit_owner_player_name must be a string");
            return;
        }
        // The two optional bridge functions are listed in the upstream future API.
        const key = is_enable == 0 || !is_enable ? "exDisableCooperateOperationWithPlayer" : "exEnableCooperateOperationWithPlayer";
        const action = getglobal(key);
        if (action !== nil) {
            action(controller_player_name, unit_owner_player_name);
        } else {
            LoggerModule.error("PlayerModule.enable_cooperate_operation_with_other_player", "missing bridge function: " + key);
        }
    }

    export function get_ai_cheat_multiplier(): number {
        return exModeGetAICheatMultiplier();
    }

    export function get_player_selected_unit_ids(player_name: PlayerEnum): [number[]|nil,number|nil] {
        if (type(player_name) !== "string") {
            LoggerModule.error("PlayerModule.get_player_selected_unit_ids", "player_name must be a string");
            return [nil, nil];
        }
        return exPlayerGetSelectedObjectIds(player_name);
    }

    export function get_player_color(player_name: PlayerEnum): Color|nil {
        if (type(player_name) !== "string") {
            LoggerModule.error("PlayerModule.get_player_color", "player_name must be a string");
            return nil;
        }
        const rgb = exPlayerGetColor(player_name);
        const r = rgb[0];
        const g = rgb[1];
        const b = rgb[2];
        if (r !== nil && g !== nil && b !== nil) {
            return ColorUtil.get_color_from_rgb(r, g, b);
        }
        return nil;
    }

    export function get_player_formation(player_name: PlayerEnum, index: number): [table|nil,number|nil] {
        if (type(player_name) !== "string") {
            LoggerModule.error("PlayerModule.get_player_formation", "player_name must be a string");
            return [nil, nil];
        }
        if (type(index) !== "number") {
            LoggerModule.error("PlayerModule.get_player_formation", "index must be a number");
            return [nil, nil];
        }
        return exPlayerGetFormationTeam(player_name, index);
    }

    export function is_player_human(player_name: PlayerEnum): boolean|nil {
        if (type(player_name) !== "string") {
            LoggerModule.error("PlayerModule.is_player_human", "player_name must be a string");
            return nil;
        }
        return EvaluateCondition("PLAYER_IS_HUMAN_OR_AI_PERSONALITY", player_name, "Human");
    }
}
