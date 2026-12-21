export namespace OreModule {
    export function reset_ore_eva(unit_table: SystemUnitTable): void {
        if (type(unit_table) !== "table") {
            LoggerModule.error("OreModule.reset_ore_eva", "unit_table is not a table");
            return;
        }
        ObjectResetOreNodeBehaviorEvaState(unit_table);
    }

    export function set_ore_gathered_amount(unit_table: SystemUnitTable, amount: number, reset_eva: boolean): void {
        if (type(unit_table) !== "table") {
            LoggerModule.error("OreModule.set_ore_gathered_amount", "unit_table is not a table");
            return;
        }
        if (type(amount) !== "number") {
            LoggerModule.error("OreModule.set_ore_gathered_amount", "amount is not a number");
            return;
        }
        if (reset_eva) {
            OreModule.reset_ore_eva(unit_table);
        }
        ObjectSetGatheredOreAmount(unit_table, amount);
    }

    export function get_ore_gathered_amount(unit_table: SystemUnitTable): number|nil {
        if (type(unit_table) !== "table") {
            LoggerModule.error("OreModule.get_ore_gathered_amount", "unit_table is not a table");
            return nil;
        }
        return ObjectGetGatheredOreAmount(unit_table);
    }

    export function get_ore_initial_amount(unit_table: SystemUnitTable): number|nil {
        if (type(unit_table) !== "table") {
            LoggerModule.error("OreModule.get_ore_initial_amount", "unit_table is not a table");
            return nil;
        }
        return ObjectGetInitialOreAmount(unit_table);
    }

    export function is_loose_ore_enable(): boolean {
        if (exIsLooseOreEnable() == 1) {
            return true;
        } else {
            return false;
        }
    }

    export function get_tiberium_crystal_left_box_cnt(object_id: number): number|nil {
        if (type(object_id) !== "number") {
            LoggerModule.error("OreModule.get_tiberium_crystal_left_box_cnt", "object_id is not a number");
            return nil;
        }
        return exTiberiumCrystalGetLeftBoxes(object_id);
    }

    export function get_tiberium_crystal_max_box_cnt(object_id: number): number|nil {
        if (type(object_id) !== "number") {
            LoggerModule.error("OreModule.get_tiberium_crystal_max_box_cnt", "object_id is not a number");
            return nil;
        }
        return exTiberiumCrystalGetMaxBoxes(object_id);
    }

    export function set_tiberium_crystal_left_box_cnt(object_id: number, boxNum: number): void {
        if (type(object_id) !== "number") {
            LoggerModule.error("OreModule.set_tiberium_crystal_left_box_cnt", "object_id is not a number");
            return;
        }
        exTiberiumCrystalSetLeftBoxes(object_id, boxNum);
    }
}
