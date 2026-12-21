export namespace StatusModule {
    export function is_unit_has_status(unit: SystemUnitTable | string, status: StatusEnum): number | nil {
        if (type(unit) !== "string" && type(unit) !== "table") {
            LoggerModule.error("StatusModule.is_unit_has_status", "unit_table_or_name must be a table or string");
            return nil;
        }
        if (type(status) !== "string") {
            LoggerModule.error("StatusModule.is_unit_has_status", "status must be a string");
            return nil;
        }
        return GameModule.from_ra3_boolean(EvaluateCondition("UNIT_HAS_OBJECT_STATUS", unit, status));
    }

    export function unit_change_status(unit: SystemUnitTable | string, statuses: StatusEnum | StatusEnum[], active: boolean | number | nil): void {
        if (type(unit) !== "string" && type(unit) !== "table") {
            LoggerModule.error("StatusModule.unit_change_status", "unitTableOrName must be a table or string, but " + type(unit));
            return;
        }
        if (type(statuses) === "string") {
            ExecuteAction("UNIT_CHANGE_OBJECT_STATUS", unit, statuses, GameModule.to_ra3_boolean(active));
        } else if (type(statuses) === "table") {
            for (const status of statuses) {
                ExecuteAction("UNIT_CHANGE_OBJECT_STATUS", unit, status, GameModule.to_ra3_boolean(active));
            }
        } else {
            LoggerModule.error("StatusModule.unit_change_status", "statuses must be a table or string");
        }
    }
}
