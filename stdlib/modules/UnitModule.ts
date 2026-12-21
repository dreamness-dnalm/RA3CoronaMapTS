declare function setglobal(key: string, callback: function): void;
export namespace UnitModule {
    export function from_name(name: string): SystemUnitTable|nil {
        return GetObjectByScriptName(name);
    }

    export function from_id(id: number): SystemUnitTable|nil {
        return GetObjectById(id);
    }

    export function to_id(unit_table: SystemUnitTable): number|nil {
        return ObjectGetId(unit_table);
    }

    export function get_instance_id(object_id: number): number {
        return ObjectGetInstanceId(object_id);
    }

    export function get_instance_id_hex(object_id: number): string {
        return ObjectGetInstanceIdHexString(object_id);
    }

    export function equals(unitTable1: SystemUnitTable, unitTable2: SystemUnitTable): boolean {
        return ObjectsIsSame(unitTable1, unitTable2);
    }

    export function alive(unitTable: SystemUnitTable): boolean {
        return ObjectIsAlive(unitTable);
    }

    export function create_and_name_unit_at_waypoint(name: string, thing: string, team_name: string, waypoint_name: string): void {
        if (type(name) !== "string") {
            LoggerModule.error("UnitModule.create_and_name_unit_at_waypoint", "name must be a string");
            return;
        }
        if (type(thing) !== "string") {
            LoggerModule.error("UnitModule.create_and_name_unit_at_waypoint", "thing must be a string");
            return;
        }
        if (type(team_name) !== "string") {
            LoggerModule.error("UnitModule.create_and_name_unit_at_waypoint", "team_name must be a string");
            return;
        }
        if (type(waypoint_name) !== "string") {
            LoggerModule.error("UnitModule.create_and_name_unit_at_waypoint", "waypoint_name must be a string");
            return;
        }
        ExecuteAction("CREATE_NAMED_ON_TEAM_AT_WAYPOINT", name, thing, team_name, waypoint_name);
    }

    export function delete(unit_table_or_name: SystemUnitTable|string): void {
        if (type(unit_table_or_name) !== "string" && type(unit_table_or_name) !== "table") {
            LoggerModule.error("unitFuncs.delete", "unit_table_or_name must be a string or table");
        }
        ExecuteAction("NAMED_DELETE", unit_table_or_name);
    }

    export function sell(unit_table_or_name: SystemUnitTable|string): void {
        if (type(unit_table_or_name) !== "string" && type(unit_table_or_name) !== "table") {
            LoggerModule.error("UnitModule.sell_out", "unit_table_or_name must be a string or table");
        }
        ExecuteAction("SELL_OBJECT", unit_table_or_name);
    }

    export function name_unit(name: string, unit_table: SystemUnitTable): void {
        if (type(unit_table) !== "table") {
            LoggerModule.error("unitFuncs.nameUnit", "unit_table must be a table");
        }
        if (type(name) !== "string") {
            LoggerModule.error("unitFuncs.nameUnit", "name must be a string");
        }
        ExecuteAction("SET_UNIT_REFERENCE", name, unit_table);
    }

    export function set_owner_player(unit_table_or_name: SystemUnitTable|string, player_name: PlayerEnum): void {
        if (type(unit_table_or_name) !== "string" && type(unit_table_or_name) !== "table") {
            LoggerModule.error("UnitModule.set_owner_player", "unit_table_or_name must be a table or string");
        }
        if (type(player_name) !== "string") {
            LoggerModule.error("UnitModule.set_owner_player", "player_name must be a string");
        }
        ExecuteAction("NAMED_TRANSFER_OWNERSHIP_PLAYER", unit_table_or_name, player_name);
    }

    export function get_producer_object(unit_table: SystemUnitTable): SystemUnitTable|nil {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitModule.get_producer_object", "unit_table must be a table");
            return nil;
        }
        return ObjectGetProducerObject(unit_table);
    }

    export function register_create_event(thing: ThingEnum): void {
        if (type(thing) !== "string") {
            LoggerModule.error("UnitModule.register_create_event", "thing must be a string");
            return;
        }
        exObjectRegisterCreateEvent(thing);
    }

    export function register_create_event_callback(func: function): void {
        if (type(func) !== "function") {
            LoggerModule.error("UnitModule.register_create_event_callback", "func must be a function");
            return;
        }
        setglobal("onUnitCreateEvent", func);
    }

    export function set_fog_clearing_distance(unit_id: number, distance: number): void {
        if (type(unit_id) !== "number") {
            LoggerModule.error("UnitModule.set_fog_clearing_distance", "unit_id must be a number");
            return;
        }
        if (type(distance) !== "number") {
            LoggerModule.error("UnitModule.set_fog_clearing_distance", "distance must be a number");
            return;
        }
        if (!MathUtil.is_integer(distance)) {
            LoggerModule.error("UnitModule.set_fog_clearing_distance", "distance must be an integer");
            return;
        }
        exObjectSetShroudClearingDistance(unit_id, distance);
    }

    export function set_vision_range(unit_id: number, distance: number): void {
        if (type(unit_id) !== "number") {
            LoggerModule.error("UnitModule.set_vision_range", "unit_id must be a number");
            return;
        }
        if (type(distance) !== "number") {
            LoggerModule.error("UnitModule.set_vision_range", "distance must be a number");
            return;
        }
        if (!MathUtil.is_integer(distance)) {
            LoggerModule.error("UnitModule.set_vision_range", "distance must be an integer");
            return;
        }
        exObjectSetVisionRange(unit_id, distance);
    }

    export function get_temporary_owned_unit_id(unit_id: number): number|nil {
        return exObjectGetTemporaryOwnedObjectId(unit_id);
    }

    export function is_in_player_sight(unit_name_or_table: SystemUnitTable|string, player_name: PlayerEnum): number|boolean|nil {
        return FogModule.is_unit_in_sight(player_name, unit_name_or_table);
    }

    export function suffer_freeze_damage(object_id: number, amount: number): void {
        if (type(object_id) !== "number") {
            LoggerModule.error("UnitModule.suffer_freeze_damage", "object_id must be a number");
            return;
        }
        if (type(amount) !== "number") {
            LoggerModule.error("UnitModule.suffer_freeze_damage", "amount must be a number");
            return;
        }
        exObjectDealSecondaryDamage(object_id, amount);
    }

    export function get_freeze_damage(object_id: number): number|nil {
        if (type(object_id) !== "number") {
            LoggerModule.error("UnitModule.get_current_freeze_damage", "object_id must be a number");
            return nil;
        }
        return exObjectGetCurrentSecondaryDamage(object_id);
    }

    export function is_disabled(unit_table: SystemUnitTable, status?: UnitDisabledStatusEnum|UnitDisabledStatusEnum[]|nil): boolean|nil {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitModule.is_disabled", "unit_table must be a table");
            return nil;
        }
        if (status == nil) {
            return ObjectIsDisabled(unit_table);
        } else if (type(status) == "string") {
            return ObjectIsDisabled(unit_table, status);
        } else if (type(status) == "table") {
            let status_str = StringUtil.make_string(status, " ");
            return ObjectIsDisabled(unit_table, status_str);
        } else {
            LoggerModule.error("UnitModule.is_disabled", "status must be a string or table");
            return nil;
        }
    }
}
