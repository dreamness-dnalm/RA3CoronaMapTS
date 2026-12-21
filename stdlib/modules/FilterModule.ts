enum AreaDistTypeEnum {
    CENTER_2D = "CENTER_2D",
    EXTENTS_3D = "EXTENTS_3D",
    SPHERE = "SPHERE"
}
enum FilterRuleEnum {
    ANY = "ANY", ALL = "ALL", NONE = "NONE"
}
enum FilterRelationshipEnum {
    ENEMIES = "ENEMIES", NEUTRAL = "NEUTRAL", SELF = "SELF",
    SAME_PLAYER = "SAME_PLAYER", ALLIES = "ALLIES"
}

interface AreaConfig {
    X: number;
    Y: number;
    Z: number;
    Radius: number;
    DistType: AreaDistTypeEnum;
}

export namespace FilterModule {
    export function filter_units(reference: SystemUnitTable | nil, area: AreaConfig, filter: SystemFilter | nil): [SystemUnitTable[] | nil, number | nil] {
        return ObjectFindObjects(reference, area, filter);
    }

    export function create_filter_by_config(config: table): SystemFilter {
        return CreateObjectFilter(config);
    }

    export function create_filter(
        rule: FilterRuleEnum | nil, relationships: FilterRelationshipEnum[] | nil,
        includedKinds: KindOfEnum[] | nil, excludedKinds: KindOfEnum[] | nil,
        includedStatuses: StatusEnum[] | nil, excludedStatuses: StatusEnum[] | nil,
        includedThings: ThingEnum[] | nil, excludedThings: ThingEnum[] | nil
    ): SystemFilter {
        const config = {
            Rule: rule,
            Relationship: relationships !== nil ? StringUtil.make_string(relationships, " ") : nil,
            Include: includedKinds !== nil ? StringUtil.make_string(includedKinds, " ") : nil,
            Exclude: excludedKinds !== nil ? StringUtil.make_string(excludedKinds, " ") : nil,
            StatusBitFlags: includedStatuses !== nil ? StringUtil.make_string(includedStatuses, " ") : nil,
            StatusBitFlagsExclude: excludedStatuses !== nil ? StringUtil.make_string(excludedStatuses, " ") : nil,
            IncludeThing: includedThings,
            ExcludeThing: excludedThings
        };
        return FilterModule.create_filter_by_config(config);
    }

    export function create_area_config(x: number, y: number, z: number, radius: number, dist: AreaDistTypeEnum): AreaConfig {
        return { X: x, Y: y, Z: z, Radius: radius, DistType: dist };
    }

    export function is_unit_pass_filter(unit: SystemUnitTable, reference: SystemUnitTable | nil, filter: SystemFilter): boolean | nil {
        return ObjectTestTargetObjectWithFilter(reference, unit, filter);
    }
}
