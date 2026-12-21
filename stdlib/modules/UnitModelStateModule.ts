export namespace UnitModelStateModule {
    export function add_unit_model_state(unit_name_or_table: string|SystemUnitTable, model_state_name: string, duration_seconds: number|nil): void {
        if (type(unit_name_or_table) !== "string" && type(unit_name_or_table) !== "table") {
            LoggerModule.error("UnitModelStateModule.add_unit_model_state", "unit_name_or_table must be a string or table");
            return;
        }
        if (type(model_state_name) !== "string") {
            LoggerModule.error("UnitModelStateModule.add_unit_model_state", "model_state_name must be a string");
            return;
        }
        if (type(duration_seconds) !== "number" && type(duration_seconds) !== nil) {
            LoggerModule.error("UnitModelStateModule.add_unit_model_state", "duration_seconds must be a number or nil");
            return;
        }
        if (duration_seconds == nil) {
            ExecuteAction("UNIT_SET_MODELCONDITION_GENERIC", unit_name_or_table, model_state_name);
        } else {
            ExecuteAction("UNIT_SET_MODELCONDITION_GENERIC", unit_name_or_table, model_state_name, duration_seconds);
        }
    }

    export function remove_unit_model_state(unit_name_or_table: string|SystemUnitTable, model_state_name: string): void {
        if (type(unit_name_or_table) !== "string" && type(unit_name_or_table) !== "table") {
            LoggerModule.error("UnitModelStateModule.remove_unit_model_state", "unit_name_or_table must be a string or table");
            return;
        }
        if (type(model_state_name) !== "string") {
            LoggerModule.error("UnitModelStateModule.remove_unit_model_state", "model_state_name must be a string");
            return;
        }
        ExecuteAction("UNIT_CLEAR_MODELCONDITION", unit_name_or_table, model_state_name);
    }

    export function is_unit_has_model_state(unit_name_or_table: string|SystemUnitTable, model_state_name: string): number|nil {
        if (type(unit_name_or_table) !== "string" && type(unit_name_or_table) !== "table") {
            LoggerModule.error("UnitModelStateModule.is_unit_has_model_state", "unit_name_or_table must be a string or table, but: " + tostring(type(unit_name_or_table)));
            return nil;
        }
        if (type(model_state_name) !== "string") {
            LoggerModule.error("UnitModelStateModule.is_unit_has_model_state", "model_state_name must be a string");
            return nil;
        }
        return GameModule.from_ra3_boolean(EvaluateCondition("UNIT_HAS_MODELCONDITION", unit_name_or_table, model_state_name));
    }
}
