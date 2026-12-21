export namespace MoneyModule {
    export function get_player_money(player_name: PlayerEnum): number|nil {
        if (type(player_name) !== "string") {
            LoggerModule.error("MoneyModule.get_player_money", "player_name must be a string");
            return nil;
        }
        return exPlayerGetCurrentMoney(player_name);
    }

    export function add_player_money(player_name: PlayerEnum, money: number): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("MoneyModule.add_player_money", "player_name must be a string");
        }
        if (type(money) !== "number") {
            LoggerModule.error("MoneyModule.add_player_money", "money must be a number");
        }
        ExecuteAction("PLAYER_GIVE_MONEY", player_name, money);
    }

    export function set_player_money(player_name: PlayerEnum, money: number): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("MoneyModule.set_player_money", "player_name must be a string");
        }
        if (type(money) !== "number") {
            LoggerModule.error("MoneyModule.set_player_money", "money must be a number");
        }
        ExecuteAction("PLAYER_SET_MONEY", player_name, money);
    }

    export function get_cheat_multiplier(): number {
        return exModeGetCheatMultiplier();
    }

    export function get_unit_money_value(unit_table: SystemUnitTable, producer_table: SystemUnitTable|nil, custom_cost: number|nil): number|nil {
        if (type(unit_table) !== "table") {
            LoggerModule.error("MoneyModule.get_money_value", "unit_table must be a table");
            return nil;
        }
        return ObjectGetValue(unit_table, producer_table, custom_cost);
    }

    export function get_player_all_units_money_value(unit_table_or_player_string: SystemUnitTable|string): number {
        return GetPlayerAllUnitsValue(unit_table_or_player_string);
    }
}
