export class Filter {
    readonly system_filter: SystemFilter;

    constructor(handle: SystemFilter) {
        this.system_filter = handle;
    }

    filter_units(area: AreaConfig, reference: Unit | nil): [Unit[] | nil, number | nil] {
        let base: SystemUnitTable | nil = nil;
        if (reference !== nil) {
            base = reference.unit_table;
            if (base === nil) {
                LoggerModule.error("Filter:filter_units", "Unit.unit_table should be not be nil");
                return [nil, nil];
            }
        }
        const [tables, count] = FilterModule.filter_units(base, area, this.system_filter);
        if (tables !== nil && count !== nil) {
            const units: Unit[] = [];
            for (let i = 0; i < count; i++) {
                const unit = UnitHelper.get_unit_from_table(tables[i]);
                if (unit !== nil) {
                    units.push(unit);
                } else {
                    LoggerModule.error("Filter:filter_units", "build_unit failed");
                }
            }
            return [units, units.length];
        }
        LoggerModule.error("Filter:filter_units", "filter_units failed");
        return [nil, nil];
    }

    is_pass(unit: Unit, reference: Unit | nil): boolean | nil {
        if (unit === nil) { return nil; }
        let base: SystemUnitTable | nil = nil;
        if (reference !== nil) { base = reference.unit_table; }
        return FilterModule.is_unit_pass_filter(unit.unit_table, base, this.system_filter);
    }
}
