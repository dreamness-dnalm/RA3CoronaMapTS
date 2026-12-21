declare function floor(n: number): number;
export namespace PowerModule {
    export function get_player_power_produced(player_name: PlayerEnum): number {
        if (type(player_name) !== "string") {
            LoggerModule.error("PowerModule.get_player_power_produced", "player_name must be a string");
        }
        return exPlayerGetProducePower(player_name);
    }

    export function get_player_power_consumed(player_name: PlayerEnum): number {
        if (type(player_name) !== "string") {
            LoggerModule.error("PowerModule.get_player_power_consumed", "player_name must be a string");
        }
        return exPlayerGetConsumePower(player_name);
    }

    export function set_base_power(player_name: PlayerEnum, value: number): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("PowerModule.set_base_power", "player_name must be a string");
            return;
        }
        if (type(value) !== "number") {
            LoggerModule.error("PowerModule.set_base_power", "value must be a number");
            return;
        }
        ExecuteAction("PLAYER_SET_BASE_POWER", player_name, value);
    }

    export function is_player_has_power(player_name: PlayerEnum): boolean|nil {
        if (type(player_name) !== "string") {
            LoggerModule.error("PowerModule.isPlayerHasPower", "player_name must be a string");
            return nil;
        }
        return EvaluateCondition("PLAYER_HAS_POWER", player_name);
    }

    export function power_excess_compare(player_name: PlayerEnum, comparison: string, value: number): number|nil {
        if (type(player_name) !== "string") {
            LoggerModule.error("PowerModule.powerExcessCompare", "player_name must be a string");
            return nil;
        }
        if (type(comparison) !== "string") {
            LoggerModule.error("PowerModule.powerExcessCompare", "comparison must be a string");
            return nil;
        }
        if (type(value) !== "number") {
            LoggerModule.error("PowerModule.powerExcessCompare", "value must be a number");
            return nil;
        }
        return GameModule.from_ra3_boolean(EvaluateCondition("PLAYER_EXCESS_POWER_COMPARE_VALUE", player_name, comparison, value));
    }

    export function get_player_power_excess(player_name: PlayerEnum): number {
        if (type(player_name) !== "string") {
            LoggerModule.error("PowerModule.get_player_power_excess", "player_name must be a string");
        }
        return PowerModule.get_player_power_produced(player_name) - PowerModule.get_player_power_consumed(player_name);
    }

    export function __deprecated_get_player_power_excess(player_name: PlayerEnum, previous?: number|nil): number {
        LoggerModule.debug("PowerModule.__deprecated_get_player_power_excess", "start");
        if (type(player_name) !== "string") {
            LoggerModule.error("PowerModule.__deprecated_get_player_power_excess", "player_name must be a string");
        }
        const last_excess_power = previous ?? 50;
        if (type(last_excess_power) !== "number") {
            LoggerModule.error("PowerModule.__deprecated_get_player_power_excess", "last_excess_power must be a number");
        }
        if (PowerModule.power_excess_compare(player_name, "==", last_excess_power)) {
            return last_excess_power;
        }
        let left_value = last_excess_power;
        let right_value = last_excess_power;
        let mid_value = last_excess_power;
        if (PowerModule.power_excess_compare(player_name, ">", last_excess_power)) {
            do {
                right_value = right_value + 200;
            } while (!PowerModule.power_excess_compare(player_name, "<=", right_value));
            left_value = right_value - 200;
            mid_value = right_value;
        } else {
            do {
                left_value = left_value - 200;
            } while (!PowerModule.power_excess_compare(player_name, ">=", left_value));
            right_value = left_value + 200;
            mid_value = left_value;
        }
        while (PowerModule.power_excess_compare(player_name, "~=", mid_value)) {
            mid_value = floor((left_value + right_value) / 2 / 5) * 5;
            if (PowerModule.power_excess_compare(player_name, "<", mid_value)) {
                right_value = mid_value - 5;
            } else if (PowerModule.power_excess_compare(player_name, ">", mid_value)) {
                left_value = mid_value + 5;
            }
        }
        LoggerModule.debug("PowerModule.__deprecated_get_player_power_excess", "done");
        return mid_value;
    }
}
