declare function ra3ts_new_Unit(id: number, name: string, handle: SystemUnitTable): Unit;

export namespace UnitHelper {
    export let __unit_auto_number: number = 0;

    export function get_unit_auto_name(): string {
        UnitHelper.__unit_auto_number++;
        return "name_temp_name__" + tostring(UnitHelper.__unit_auto_number);
    }

    export function build_unit(handle: SystemUnitTable | nil, name: string | nil): Unit | nil {
        if (handle !== nil) {
            const id = UnitModule.to_id(handle);
            if (id !== nil) {
                const finalName = name ?? ("name_temp_name__id_" + tostring(id));
                if (name === nil) {
                    UnitModule.name_unit(finalName, handle);
                }
                return ra3ts_new_Unit(id, finalName, handle);
            }
        }
        return nil;
    }

    export function get_unit_from_name(name: string): Unit | nil {
        return UnitHelper.build_unit(UnitModule.from_name(name), name);
    }

    export function get_unit_from_id(id: number): Unit | nil {
        return UnitHelper.build_unit(UnitModule.from_id(id), nil);
    }

    export function get_unit_from_table(handle: SystemUnitTable | nil): Unit | nil {
        return UnitHelper.build_unit(handle, nil);
    }
}
