export namespace AbilityModule {
    export function unit_use_ability(unit_table_or_name: string|SystemUnitTable, ability_name: AbilityEnum): void {
        if (type(unit_table_or_name) !== "string" && type(unit_table_or_name) !== "table") {
            LoggerModule.error("AbilityModule.unit_use_ability", "unit_table_or_name must be a string");
        }
        if (type(ability_name) !== "string") {
            LoggerModule.error("AbilityModule.unit_use_ability", "ability_name must be a string");
        }
        ExecuteAction("NAMED_USE_COMMANDBUTTON_ABILITY", unit_table_or_name, ability_name);
    }

    export function unit_use_ability_at_waypoint(unit_table_or_name: string|SystemUnitTable, ability_name: AbilityEnum, waypoint: string): void {
        if (type(unit_table_or_name) !== "string" && type(unit_table_or_name) !== "table") {
            LoggerModule.error("AbilityModule.unit_use_ability_at_waypoint", "unit_table_or_name must be a string");
        }
        if (type(ability_name) !== "string") {
            LoggerModule.error("AbilityModule.unit_use_ability_at_waypoint", "ability_name must be a string");
        }
        if (type(waypoint) !== "string") {
            LoggerModule.error("AbilityModule.unit_use_ability_at_waypoint", "waypoint must be a string");
        }
        ExecuteAction("NAMED_USE_COMMANDBUTTON_ABILITY_AT_WAYPOINT", unit_table_or_name, ability_name, waypoint);
    }

    export function unit_use_ability_on_unit(unit_name: string, ability_name: AbilityEnum, target_unit_name: string): void {
        if (type(unit_name) !== "string") {
            LoggerModule.error("AbilityModule.unit_use_ability_on_unit", "unit_name must be a string");
        }
        if (type(ability_name) !== "string") {
            LoggerModule.error("AbilityModule.unit_use_ability_on_unit", "ability_name must be a string");
        }
        if (type(target_unit_name) !== "string") {
            LoggerModule.error("AbilityModule.unit_use_ability_on_unit", "target_unit_name must be a string");
        }
        ExecuteAction("NAMED_USE_COMMANDBUTTON_ABILITY_ON_NAMED", unit_name, ability_name, target_unit_name);
    }
}
