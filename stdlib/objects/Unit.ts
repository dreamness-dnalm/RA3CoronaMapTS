export class Unit {
    readonly id: number;
    name: string;
    readonly unit_table: SystemUnitTable;

    constructor(id: number, name: string, handle: SystemUnitTable) {
        this.id = id;
        this.name = name;
        this.unit_table = handle;
    }

    set_name(name: string): void {
        if (type(name) !== "string") {
            LoggerModule.error("Unit:set_name", "name must be a string");
        }
        UnitModule.name_unit(name, this.unit_table);
        this.name = name;
    }

    equals(other_unit: Unit|nil): boolean|nil {
        if (other_unit !== nil) { return this.id === other_unit.id; }
        return nil;
    }

    is_thing(thing_name: ThingEnum): boolean {
        return GameModule.get_string_fast_hash(thing_name) == UnitModule.get_instance_id(this.id);
    }

    get_instance_id(): number {
        return UnitModule.get_instance_id(this.id);
    }

    get_instance_id_hex(): string {
        return UnitModule.get_instance_id_hex(this.id);
    }

    get_owner_player(): PlayerEnum {
        return PlayerModule.get_player_name(this.unit_table);
    }

    set_owner_player(player_name: PlayerEnum): void {
        UnitModule.set_owner_player(this.unit_table, player_name);
    }

    delete(): void {
        UnitModule.delete(this.unit_table);
    }

    kill(): void {
        UnitHealthModule.kill_unit(this.unit_table);
    }

    /**
     * 检查当前单位是否存活。
     * @returns 引擎返回的存活状态。
     * @example if (guard !== nil && guard.is_alive()) { print(guard.name); }
     */
    is_alive(): boolean {
        return UnitModule.alive(this.unit_table);
    }

    sell(): void {
        UnitModule.sell(this.unit_table);
    }

    use_ability(ability_name: AbilityEnum): void {
        if (type(ability_name) !== "string") {
            LoggerModule.error("Unit:use_ability", "ability_name must be a string");
        }
        AbilityModule.unit_use_ability(this.unit_table, ability_name);
    }

    use_ability_at_waypoint(ability_name: AbilityEnum, waypoint: string): void {
        if (type(ability_name) !== "string") {
            LoggerModule.error("Unit:use_ability_at_waypoint", "ability_name must be a string");
        }
        if (type(waypoint) !== "string") {
            LoggerModule.error("Unit:use_ability_at_waypoint", "waypoint must be a string");
        }
        AbilityModule.unit_use_ability_at_waypoint(this.unit_table, ability_name, waypoint);
    }

    use_ability_on_unit(ability_name: AbilityEnum, target_unit: Unit): void {
        if (type(ability_name) !== "string") {
            LoggerModule.error("Unit:use_ability_on_unit", "ability_name must be a string");
        }
        if (target_unit == nil) {
            LoggerModule.error("Unit:use_ability_on_unit", "target_unit must be a Unit");
        }
        if (type(target_unit.name) !== "string") {
            LoggerModule.error("Unit:use_ability_on_unit", "target_unit.name must be a string");
        }
        if (type(this.name) !== "string") {
            LoggerModule.error("Unit:use_ability_on_unit", "self.name must be a string");
        }
        AbilityModule.unit_use_ability_on_unit(this.name, ability_name, target_unit.name);
    }

    add_status(statuses: StatusEnum|StatusEnum[]): void {
        if (type(statuses) !== "table" && type(statuses) !== "string") {
            LoggerModule.error("Unit:add_status", "statuses type error: " + type(statuses));
            return;
        }
        StatusModule.unit_change_status(this.unit_table, statuses, 1);
    }

    remove_status(statuses: StatusEnum|StatusEnum[]): void {
        if (type(statuses) !== "table" && type(statuses) !== "string") {
            LoggerModule.error("Unit:remove_status", "statuses type error: " + type(statuses));
            return;
        }
        StatusModule.unit_change_status(this.unit_table, statuses, nil);
    }

    is_has_status(status: StatusEnum): number|nil {
        return StatusModule.is_unit_has_status(this.unit_table, status);
    }

    add_modifier(modifiers: AttributeModifierEnum|AttributeModifierEnum[], frame_cnt: number|nil): void {
        if (type(modifiers) !== "table" && type(modifiers) !== "string") {
            LoggerModule.error("Unit:add_Modifier", "modifiers type error: " + type(modifiers));
            return;
        }
        AttributeModifierModule.add_modifier(this.unit_table, modifiers, frame_cnt);
    }

    remove_modifier(modifiers: AttributeModifierEnum|AttributeModifierEnum[]): void {
        if (type(modifiers) !== "table" && type(modifiers) !== "string") {
            LoggerModule.error("Unit:remove_modifier", "modifiers type error: " + type(modifiers));
            return;
        }
        AttributeModifierModule.remove_modifier(this.unit_table, modifiers);
    }

    add_model_state(model_states: ModelStateEnum|ModelStateEnum[], duration_seconds: number|nil): void {
        if (type(model_states) === "string") {
            UnitModelStateModule.add_unit_model_state(this.unit_table, model_states, duration_seconds);
        } else if (type(model_states) === "table") {
            for (const ms of model_states) {
                if (type(ms) === "string") {
                    UnitModelStateModule.add_unit_model_state(this.unit_table, ms, duration_seconds);
                } else {
                    LoggerModule.error("Unit:add_model_state", "bad model_state");
                }
            }
        } else {
            LoggerModule.error("Unit:add_model_state", "bad model_states");
        }
    }

    remove_model_state(model_states: ModelStateEnum|ModelStateEnum[]): void {
        if (type(model_states) === "string") {
            UnitModelStateModule.remove_unit_model_state(this.unit_table, model_states);
        } else if (type(model_states) === "table") {
            for (const ms of model_states) {
                if (type(ms) === "string") {
                    UnitModelStateModule.remove_unit_model_state(this.unit_table, ms);
                } else {
                    LoggerModule.error("Unit:remove_model_state", "bad model_state");
                }
            }
        } else {
            LoggerModule.error("Unit:remove_model_state", "bad model_states");
        }
    }

    is_has_model_state(model_state_name: string): number|nil {
        if (type(model_state_name) !== "string") {
            LoggerModule.error("Unit:is_has_model_state", "model_state_name must be a string");
            return nil;
        }
        return UnitModelStateModule.is_unit_has_model_state(this.unit_table, model_state_name);
    }

    get_health(): number | nil {
        return UnitHealthModule.get_health(this.unit_table);
    }

    get_max_health(): number | nil {
        return UnitHealthModule.get_max_health(this.id);
    }

    set_max_health(max_health: number): void {
        UnitHealthModule.set_max_health(this.name, max_health);
    }

    set_health(health: number): void {
        if (type(health) !== "number") {
            LoggerModule.error("Unit:set_health", "health should be number");
            return;
        }
        UnitHealthModule.set_health(this.unit_table, health);
    }

    set_health_percentage(percentage: number): void {
        UnitHealthModule.set_unit_health_percentage(this.name, percentage);
    }

    suffer_damage(point: number): void {
        UnitHealthModule.unit_suffer_damage(this.unit_table, point);
    }

    suffer_freeze_damage(amount: number): void {
        UnitModule.suffer_freeze_damage(this.id, amount);
    }

    get_freeze_damage(): number|nil {
        return UnitModule.get_freeze_damage(this.id);
    }

    fire_with_temp_weapon(weapon_name: WeaponEnum, x: number, y: number, z: number, target_unit: Unit|nil): void {
        if (type(weapon_name) !== "string") {
            LoggerModule.error("Unit:fire_with_temp_weapon", "weapon_name must be a string");
        }
        if (type(x) !== "number" || type(y) !== "number" || type(z) !== "number") {
            LoggerModule.error("Unit:fire_with_temp_weapon", "x, y, z must be a number");
        }
        if (target_unit !== nil && type(target_unit) !== "table") {
            LoggerModule.error("Unit:fire_with_temp_weapon", "target_unit must be a table or nil");
        }
        if (target_unit == nil) {
            UnitWeaponModule.fire_with_temp_weapon(this.unit_table, weapon_name, x, y, z, nil);
        } else if (target_unit !== nil) {
            UnitWeaponModule.fire_with_temp_weapon(this.unit_table, weapon_name, x, y, z, target_unit.unit_table);
        }
    }

    set_weapon_ammo_cnt(weapon_slot_id: number, weapon_ording: number, weapon_index: number, ammo_cnt: number): void {
        if (type(weapon_slot_id) !== "number") {
            LoggerModule.error("Unit:set_weapon_ammo_cnt", "weapon_slot_id must be a number");
            return;
        }
        if (type(weapon_ording) !== "number") {
            LoggerModule.error("Unit:set_weapon_ammo_cnt", "weapon_ording must be a number");
            return;
        }
        if (type(weapon_index) !== "number") {
            LoggerModule.error("Unit:set_weapon_ammo_cnt", "weapon_index must be a number");
            return;
        }
        if (type(ammo_cnt) !== "number") {
            LoggerModule.error("Unit:set_weapon_ammo_cnt", "ammo_cnt must be a number");
            return;
        }
        UnitWeaponModule.set_weapon_ammo_cnt(this.unit_table, weapon_slot_id, weapon_ording, weapon_index, ammo_cnt);
    }

    get_weapon_ammo_cnt(weapon_slot_id: number, weapon_ording: number, weapon_index: number): number|nil {
        if (type(weapon_slot_id) !== "number") {
            LoggerModule.error("Unit:get_weapon_ammo_cnt", "weapon_slot_id must be a number");
            return nil;
        }
        if (type(weapon_ording) !== "number") {
            LoggerModule.error("Unit:get_weapon_ammo_cnt", "weapon_ording must be a number");
            return nil;
        }
        if (type(weapon_index) !== "number") {
            LoggerModule.error("Unit:get_weapon_ammo_cnt", "weapon_index must be a number");
            return nil;
        }
        return UnitWeaponModule.get_weapon_ammo_cnt(this.unit_table, weapon_slot_id, weapon_ording, weapon_index);
    }

    get_weapon_max_ammo_cnt(weapon_slot_id: number, weapon_ording: number, weapon_index: number): number|nil {
        return UnitWeaponModule.get_weapon_max_ammo_cnt(this.unit_table, weapon_slot_id, weapon_ording, weapon_index);
    }

    garrison_other_unit(parent_unit: Unit): void {
        if (type(parent_unit) !== "table") {
            LoggerModule.error("Unit:garrison_other_unit", "parent_unit must be a table");
        }
        GarrisonModule.garrison(parent_unit.name, this.name);
    }

    cancel_garrison(): void {
        GarrisonModule.leave(this.unit_table);
    }

    empty_garrison_inside(): void {
        GarrisonModule.empty(this.name);
    }

    get_parent_unit(): Unit|nil {
        let parent_unit_table = GarrisonModule.get_parent_unit(this.unit_table);
        if (parent_unit_table == nil) {
            return nil;
        }
        return UnitHelper.get_unit_from_table(parent_unit_table);
    }

    get_child_units(): [Unit[],number] {
        const [children, count] = GarrisonModule.get_child_units(this.unit_table);
        const result: Unit[] = [];
        if (children !== nil) {
            for (let i = 0; i < count; i++) {
                const child = UnitHelper.get_unit_from_table(children[i]);
                if (child !== nil) { result.push(child); }
            }
        }
        return [result, count];
    }

    is_enabled_upgrade(upgrade_name: UpgradeEnum): number|nil {
        return UpgradeModule.unit_has_upgrade(this.unit_table, upgrade_name);
    }

    enable_upgrade(upgrade_name: UpgradeEnum, is_allow: boolean): void {
        UpgradeModule.unit_enable_upgrade(this.unit_table, upgrade_name, is_allow);
    }

    set_fog_clearing_distance(distance: number): void {
        UnitModule.set_fog_clearing_distance(this.id, distance);
    }

    set_vision_range(distance: number): void {
        UnitModule.set_vision_range(this.id, distance);
    }

    get_temporary_owned_unit(): Unit|nil {
        const id = UnitModule.get_temporary_owned_unit_id(this.id);
        if (id !== nil) { return UnitHelper.get_unit_from_id(id); }
        return nil;
    }

    get_rally_pos(): [number|nil,number|nil,number|nil] {
        return UnitRallyModule.get_rally_pos(this.id);
    }

    set_rally_pos(x: number, y: number, z: number): void {
        UnitRallyModule.set_rally_pos(this.id, x, y, z);
    }

    get_money_value(producer_unit: Unit|nil): number|nil {
        if (producer_unit !== nil) {
            if (type(producer_unit) === "table") {
                return MoneyModule.get_unit_money_value(this.unit_table, producer_unit.unit_table, nil);
            }
            LoggerModule.error("Unit:get_money_value", "producer_unit must be a Unit or nil");
            return nil;
        }
        return MoneyModule.get_unit_money_value(this.unit_table, nil, nil);
    }

    get_producer_unit(): Unit|nil {
        let producer_unit_table = UnitModule.get_producer_object(this.unit_table);
        if (producer_unit_table == nil) {
            return nil;
        }
        return UnitHelper.get_unit_from_table(producer_unit_table);
    }

    is_disabled(status?: UnitDisabledStatusEnum|UnitDisabledStatusEnum[]|nil): boolean|nil {
        return UnitModule.is_disabled(this.unit_table, status);
    }
}
