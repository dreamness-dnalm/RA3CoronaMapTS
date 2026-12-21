enum StanceEnum { GUARD = 0, AGGRESSIVE = 1, HOLD_POSITION = 2, HOLD_FIRE = 3 }
export namespace UnitAttackModule {
    export function attack_unit(attacker_unit_table_or_name: SystemUnitTable|string, target_unit_table_or_name: SystemUnitTable|string, is_force_attack: boolean): void {
        if (type(attacker_unit_table_or_name) !== "string" && type(attacker_unit_table_or_name) !== "table") {
            LoggerModule.error("UnitAttackModule.attack_unit", "attacker_unit_table_or_name must be a string or a table");
        }
        if (type(target_unit_table_or_name) !== "string" && type(target_unit_table_or_name) !== "table") {
            LoggerModule.error("UnitAttackModule.attack_unit", "target_unit_table_or_name must be a string or a table");
        }
        if (is_force_attack) {
            ExecuteAction("NAMED_FORCE_ATTACK_NAMED", attacker_unit_table_or_name, target_unit_table_or_name);
        } else {
            ExecuteAction("NAMED_ATTACK_NAMED", attacker_unit_table_or_name, target_unit_table_or_name);
        }
    }

    export function attack_waypoint(attacker_unit_table_or_name: SystemUnitTable|string, waypoint_name: string): void {
        if (type(attacker_unit_table_or_name) !== "string" && type(attacker_unit_table_or_name) !== "table") {
            LoggerModule.error("UnitAttackModule.attack_waypoint", "attacker_unit_table_or_name must be a string or a table");
        }
        if (type(waypoint_name) !== "string") {
            LoggerModule.error("UnitAttackModule.attack_waypoint", "waypoint_name must be a string");
        }
        ExecuteAction("NAMED_FORCE_ATTACK_WAYPOINT", attacker_unit_table_or_name, waypoint_name);
    }

    export function hunt(attacker_unit_table_or_name: SystemUnitTable|string): void {
        if (type(attacker_unit_table_or_name) !== "string" && type(attacker_unit_table_or_name) !== "table") {
            LoggerModule.error("UnitAttackModule.hunt", "attacker_unit_table_or_name must be a string or a table");
        }
        ExecuteAction("NAMED_HUNT", attacker_unit_table_or_name);
    }

    export function move_attack_to_waypoint(attacker_unit_table_or_name: SystemUnitTable|string, waypoint_name: string): void {
        if (type(attacker_unit_table_or_name) !== "string" && type(attacker_unit_table_or_name) !== "table") {
            LoggerModule.error("UnitAttackModule.move_attack_to_waypoint", "attacker_unit_table_or_name must be a string or a table");
        }
        if (type(waypoint_name) !== "string") {
            LoggerModule.error("UnitAttackModule.move_attack_to_waypoint", "waypoint_name must be a string");
        }
        ExecuteAction("ATTACK_MOVE_NAMED_UNIT_TO", attacker_unit_table_or_name, waypoint_name);
    }

    export function move_attack_to_nearest_thing(attacker_unit_table_or_name: SystemUnitTable|string, nearby_thing: ThingEnum): void {
        if (type(attacker_unit_table_or_name) !== "string" && type(attacker_unit_table_or_name) !== "table") {
            LoggerModule.error("UnitAttackModule.move_attack_to_nearest_thing", "attacker_unit_table_or_name must be a string or a table");
        }
        if (type(nearby_thing) !== "string") {
            LoggerModule.error("UnitAttackModule.move_attack_to_nearest_thing", "nearby_thing must be a string");
        }
        ExecuteAction("UNIT_ATTACK_MOVE_TOWARDS_NEAREST_OBJECT_TYPE", attacker_unit_table_or_name, nearby_thing);
    }

    export function get_target_unit(unit_table: SystemUnitTable): SystemUnitTable|nil {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitAttackModule.get_target_unit", "unit_table must be a table");
            return nil;
        }
        return ObjectFindTarget(unit_table);
    }

    export function move_to_waypoint(unit_table: SystemUnitTable, waypoint_name: string): void {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitAttackModule.move_to_waypoint", "unit_table must be a table");
            return;
        }
        if (type(waypoint_name) !== "string") {
            LoggerModule.error("UnitAttackModule.move_to_waypoint", "waypoint_name must be a string");
            return;
        }
        ExecuteAction("MOVE_NAMED_UNIT_TO", unit_table, waypoint_name);
    }

    export function detonate_projectile(unit_table: SystemUnitTable, target_unit_table: SystemUnitTable|nil): void {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitAttackModule.detonate_projectile", "unit_table must be a table");
            return;
        }
        if (type(target_unit_table) !== "table" && target_unit_table !== nil) {
            LoggerModule.error("UnitAttackModule.detonate_projectile", "target_unit_table must be a table or nil");
            return;
        }
        ObjectDetonateProjectile(unit_table, target_unit_table);
    }
    export function set_stance(unit_table_or_name: SystemUnitTable|string, stance_name: StanceEnum|string|number): void {
        if (type(unit_table_or_name) !== "string" && type(unit_table_or_name) !== "table") {
            LoggerModule.error("UnitAttackModule.set_stance", "unit_table_or_name must be a string or a table");
            return;
        }
        if (type(stance_name) !== "number" && type(stance_name) !== "string") {
            LoggerModule.error("UnitAttackModule.set_stance", "stance_name must be a number or a string");
            return;
        }
        if (type(stance_name) == "string") {
            const stance = StanceEnum[stance_name];
            if (stance == nil) {
                LoggerModule.error("UnitAttackModule.set_stance", "stance_name must be a valid stance name");
                return;
            }
            ExecuteAction("UNIT_SET_STANCE", unit_table_or_name, stance);
        } else {
            ExecuteAction("UNIT_SET_STANCE", unit_table_or_name, stance_name);
        }
    }
}
