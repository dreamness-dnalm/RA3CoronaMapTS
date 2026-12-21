export namespace GarrisonModule {
    export function garrison(parent_unit_name: string, child_unit_name: string): void {
        if (type(parent_unit_name) !== "string") {
            LoggerModule.error("GarrisonModule.garrson", "parent_unit_name must be a string");
            return;
        }
        if (type(child_unit_name) !== "string") {
            LoggerModule.error("GarrisonModule.garrson", "child_unit_name must be a string");
            return;
        }
        ExecuteAction("NAMED_GARRISON_SPECIFIC_BUILDING_INSTANTLY", child_unit_name, parent_unit_name);
    }

    export function empty(parent_unit_name: string): void {
        if (type(parent_unit_name) !== "string") {
            LoggerModule.error("GarrisonModule.empty", "parent_unit_name must be a string");
            return;
        }
        ExecuteAction("EXIT_SPECIFIC_BUILDING", parent_unit_name);
    }

    export function leave(child_unit_name_or_table: SystemUnitTable|string): void {
        if (type(child_unit_name_or_table) !== "string" && type(child_unit_name_or_table) !== "table") {
            LoggerModule.error("GarrisonModule.leave", "child_unit_name_or_table must be a string or table");
            return;
        }
        ExecuteAction("NAMED_EXIT_BUILDING", child_unit_name_or_table);
    }

    export function get_parent_unit(child_unit_table: SystemUnitTable): SystemUnitTable|nil {
        if (type(child_unit_table) !== "table") {
            LoggerModule.error("GarrisonModule.get_parent_unit", "child_unit_table must be a table");
            return nil;
        }
        let ret = ObjectGetContainerObject(child_unit_table);
        return ret;
    }

    export function get_child_units(parent_unit_table: SystemUnitTable): [SystemUnitTable[]|nil,number] {
        if (type(parent_unit_table) !== "table") {
            LoggerModule.error("GarrisonModule.get_child_units", "parent_unit_table must be a table");
            return [nil, 0];
        }
        return ObjectGetContainedPassengers(parent_unit_table);
    }
}
