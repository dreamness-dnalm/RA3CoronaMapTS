export namespace UnitCreateHelper {
    export function create_unit_at_waypoint(unit_name: string, thing: string, team_name: TeamEnum|string,
        waypoint_name: string, attrs?: AttributeModifierEnum|AttributeModifierEnum[]|nil,
        attrs_frame_cnt?: number|nil, statuses?: StatusEnum|StatusEnum[]|nil): Unit|nil {
        if (type(unit_name) !== "string") {
            LoggerModule.error("UnitCreateHelper.create_unit_at_waypoint", "unit_name must be a string");
            return nil;
        }
        if (type(thing) !== "string") {
            LoggerModule.error("UnitCreateHelper.create_unit_at_waypoint", "thing must be a string");
            return nil;
        }
        if (type(team_name) !== "string") {
            LoggerModule.error("UnitCreateHelper.create_unit_at_waypoint", "team_name must be a string");
            return nil;
        }
        if (type(waypoint_name) !== "string") {
            LoggerModule.error("UnitCreateHelper.create_unit_at_waypoint", "waypoint_name must be a string");
            return nil;
        }
        if (attrs !== nil && type(attrs) !== "table" && type(attrs) !== "string") {
            LoggerModule.error("UnitCreateHelper.create_unit_at_waypoint", "attrs must be a table, string or nil");
            return nil;
        }
        if (attrs_frame_cnt !== nil && type(attrs_frame_cnt) !== "number") {
            LoggerModule.error("UnitCreateHelper.create_unit_at_waypoint", "attrs_frame_cnt must be a number or nil");
            return nil;
        }
        if (statuses !== nil && type(statuses) !== "table" && type(statuses) !== "string") {
            LoggerModule.error("UnitCreateHelper.create_unit_at_waypoint", "statuses must be a table, string or nil");
            return nil;
        }
        UnitModule.create_and_name_unit_at_waypoint(unit_name, thing, team_name, waypoint_name);
        const unit = UnitHelper.get_unit_from_name(unit_name);
        if (unit !== nil) {
            if (attrs !== nil) { unit.add_modifier(attrs, attrs_frame_cnt); }
            if (statuses !== nil) { unit.add_status(statuses); }
        }
        return unit;
    }

    export function create_refinery(ore_node_unit: Unit, faction_name: FactionEnum, player_name: PlayerEnum, waypoint_name: string): Unit|nil {
        if (type(ore_node_unit) !== "table") {
            LoggerModule.error("UnitCreateHelper.create_refinery", "ore_node_unit must be a table");
            return nil;
        }
        if (type(faction_name) !== "string") {
            LoggerModule.error("UnitCreateHelper.create_refinery", "faction_name must be a string");
            return nil;
        }
        if (type(player_name) !== "string") {
            LoggerModule.error("UnitCreateHelper.create_refinery", "player_name must be a string");
            return nil;
        }
        if (type(waypoint_name) !== "string") {
            LoggerModule.error("UnitCreateHelper.create_refinery", "waypoint_name must be a string");
            return nil;
        }
        let thing = "";
        if (faction_name == FactionEnum.ALLIED) {
            thing = "AlliedRefinery";
        } else if (faction_name == FactionEnum.SOVIET) {
            thing = "SovietRefinery";
        } else if (faction_name == FactionEnum.CELESTIAL) {
            thing = "CelestialRefinery";
        } else if (faction_name == FactionEnum.JAPAN) {
            thing = "JapanRefinery";
        } else {
            LoggerModule.error("UnitCreateHelper.create_refinery", "unknown faction");
            return nil;
        }
        const origin = ore_node_unit.get_position_vec();
        const direction = ore_node_unit.get_direction_vec();
        if (origin !== nil && direction !== nil) {
            const x = direction[0];
            const y = direction[1];
            const angle = VectorUtil.angle(direction, [1, 0, 0]);
            if (x !== nil && y !== nil && angle !== nil) {
                const cross = VectorUtil.cross2([x, y], [1, 0]);
                let rotation = angle;
                if (rotation !== rotation) { rotation = 0; }
                if (cross !== nil && cross < 0) { rotation = -rotation; }
                const offset = VectorUtil.multiply(direction, 180);
                if (offset !== nil) {
                    const position = VectorUtil.add(origin, offset);
                    const team = TeamModule.from_player_name(player_name);
                    if (position !== nil && team !== nil) {
                        const refinery = UnitCreateHelper.create_unit_at_waypoint(
                            UnitHelper.get_unit_auto_name(), thing, team, waypoint_name);
                        if (refinery !== nil) {
                            refinery.set_position_by_vec(position);
                            refinery.rotate_by_euler(0, 0, 180 - rotation);
                        }
                        return refinery;
                    }
                }
            }
        }
        return nil;
    }

    export function create_unit_with_garrison(parent_thing_name: ThingEnum, child_thing_names: ThingEnum[],
        team_name: TeamEnum|string, waypoint_name: string): [Unit|nil, Unit[]|nil] {
        if (type(parent_thing_name) !== "string") {
            LoggerModule.error("UnitCreateHelper.create_unit_with_garrison", "parent_thing_name must be a string");
            return [nil, nil];
        }
        if (type(child_thing_names) !== "table") {
            LoggerModule.error("UnitCreateHelper.create_unit_with_garrison", "child_thing_names must be a table");
            return [nil, nil];
        }
        if (type(team_name) !== "string") {
            LoggerModule.error("UnitCreateHelper.create_unit_with_garrison", "team_name must be a string");
            return [nil, nil];
        }
        if (type(waypoint_name) !== "string") {
            LoggerModule.error("UnitCreateHelper.create_unit_with_garrison", "waypoint_name must be a string");
            return [nil, nil];
        }
        const parent = UnitCreateHelper.create_unit_at_waypoint(
            UnitHelper.get_unit_auto_name(), parent_thing_name, team_name, waypoint_name);
        if (parent !== nil) {
            const children: Unit[] = [];
            for (const thing of child_thing_names) {
                const child = UnitCreateHelper.create_unit_at_waypoint(
                    UnitHelper.get_unit_auto_name(), thing, team_name, waypoint_name);
                if (child !== nil) {
                    child.garrison_other_unit(parent);
                    children.push(child);
                } else {
                    LoggerModule.error("UnitCreateHelper.create_unit_with_garrison", "failed to create passenger");
                    return [parent, children];
                }
            }
            return [parent, children];
        }
        return [nil, nil];
    }
}
