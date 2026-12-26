declare function setglobal(key: string, callback: function): void;
export namespace UnitHealthModule {
    export function get_health(unit_table: SystemUnitTable): number|nil {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitHealthModule.get_health", "unit_table should be table");
            return nil;
        }
        return ObjectGetCurrentHealth(unit_table);
    }

    export function set_health(unit_table: SystemUnitTable, health: number): void {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitHealthModule.set_health", "unit_table should be table");
            return;
        }
        if (type(health) !== "number") {
            LoggerModule.error("UnitHealthModule.set_health", "health should be number");
            return;
        }
        if (!MathUtil.is_integer(health)) {
            LoggerModule.error("UnitHealthModule.set_health", "health should be an integer");
            return;
        }
        const object_id = ObjectGetId(unit_table);
        if (object_id !== nil) {
            exObjectSetHealth(object_id, health);
        }
    }

    export function get_max_health(object_id: number): number|nil {
        if (type(object_id) !== "number") {
            LoggerModule.error("UnitHealthModule.get_max_health", "object_id should be number");
            return nil;
        }
        return exObjectGetMaxHealth(object_id);
    }

    export function set_max_health(unit_name: string, max_health: number): void {
        if (type(unit_name) !== "string") {
            LoggerModule.error("UnitHealthModule.set_max_health", "unit_name should be string");
            return;
        }
        if (type(max_health) !== "number") {
            LoggerModule.error("UnitHealthModule.set_max_health", "max_health should be number");
            return;
        }
        ExecuteAction("NAMED_SET_MAX_HEALTH", unit_name, max_health, GameModule.to_ra3_boolean(nil));
    }

    export function set_unit_health_percentage(unit_name: string, percentage: number): void {
        if (type(unit_name) !== "string") {
            LoggerModule.error("UnitHealthModule.set_unit_health_percentage", "unit_name should be string");
            return;
        }
        if (type(percentage) !== "number") {
            LoggerModule.error("UnitHealthModule.set_unit_health_percentage", "percentage should be number");
            return;
        }
        ExecuteAction("UNIT_SET_HEALTH", unit_name, percentage);
    }

    export function unit_suffer_damage(unit_name_or_table: SystemUnitTable|string, point: number): void {
        if (type(unit_name_or_table) !== "table" && type(point) !== "number") {
            LoggerModule.error("UnitHealthModule.unit_suffer_damage", "unit_name_or_table should be table or string");
            return;
        }
        if (type(point) !== "number") {
            LoggerModule.error("UnitHealthModule.unit_suffer_damage", "point should be number");
            return;
        }
        ExecuteAction("NAMED_DAMAGE", unit_name_or_table, point);
    }

    export function kill_unit(unit_name_or_table: SystemUnitTable|string): void {
        if (type(unit_name_or_table) !== "table") {
            LoggerModule.error("UnitHealthModule.kill_unit", "unit_name_or_table should be table");
            return;
        }
        ExecuteAction("NAMED_KILL", unit_name_or_table);
    }

    export function register_unit_die_event(thing: ThingEnum): void {
        if (type(thing) !== "string") {
            LoggerModule.error("UnitHealthModule.register_unit_die_event", "thing must be a string");
            return;
        }
        exObjectRegisterDieEvent(thing);
    }

    export function register_die_event_callback(func: function): void {
        if (type(func) !== "function") {
            LoggerModule.error("UnitHealthModule.register_die_event_callback", "func must be a function");
            return;
        }
        setglobal("onUnitDieEvent", func);
    }
}
