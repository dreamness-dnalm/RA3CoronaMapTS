export namespace SpecialPowerModule {
    export function is_ready(player_name: PlayerEnum, special_power_name: SpecialPowerEnum|ProtocolEnum): number|nil {
        if (type(player_name) !== "string") {
            LoggerModule.error("SpecialPowerModule.is_ready", "player_name must be a string");
        }
        if (type(special_power_name) !== "string") {
            LoggerModule.error("SpecialPowerModule.is_ready", "special_power_name must be a string");
        }
        return GameModule.from_ra3_boolean(EvaluateCondition("SKIRMISH_SPECIAL_POWER_READY", player_name, special_power_name));
    }

    export function get_remaining_cooldown_frame_cnt(object_id: number, special_power_name: SpecialPowerEnum): number {
        if (type(object_id) !== "number") {
            LoggerModule.error("SpecialPowerModule.get_remaining_cooldown_frame_cnt", "object_id must be a number");
        }
        if (type(special_power_name) !== "string") {
            LoggerModule.error("SpecialPowerModule.get_remaining_cooldown_frame_cnt", "special_power_name must be a string");
        }
        return exObjectGetSpecialCountDownFrame(object_id, special_power_name);
    }
}
