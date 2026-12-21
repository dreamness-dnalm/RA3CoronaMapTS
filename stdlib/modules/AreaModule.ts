export namespace AreaModule {
    export function is_unit_in_area(unit_table_or_name: SystemUnitTable|string, area_name: string): number|nil {
        if (type(unit_table_or_name) !== "string" && type(unit_table_or_name) !== "table") {
            LoggerModule.error("AreaModule.is_unit_in_area", "unit_table_or_name is not a string or table");
            return nil;
        }
        if (type(area_name) !== "string") {
            LoggerModule.error("AreaModule.is_unit_in_area", "area_name is not a string");
            return nil;
        }
        return GameModule.from_ra3_boolean(EvaluateCondition("NAMED_INSIDE_AREA", unit_table_or_name, area_name));
    }
}
