declare function getglobal(key: string): table;
declare function setglobal(key: string, value: table): void;
export namespace UnitWeaponModule {

    export function fire_with_temp_weapon(unit_table: SystemUnitTable, weapon_name: WeaponEnum, x: number, y: number, z: number, target_unit_table: SystemUnitTable|nil): void {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitWeaponMododule.fire_with_temp_weapon", "unitTable must be a table");
            return;
        }
        if (type(weapon_name) !== "string") {
            LoggerModule.error("UnitWeaponMododule.fire_with_temp_weapon", "weaponName must be a string");
            return;
        }
        if (type(x) !== "number" || type(y) !== "number" || type(z) !== "number") {
            LoggerModule.error("UnitWeaponMododule.fire_with_temp_weapon", "x, y, z must be a number");
            return;
        }
        if (target_unit_table !== nil && type(target_unit_table) !== "table") {
            LoggerModule.error("UnitWeaponMododule.fire_with_temp_weapon", "target_unit_table must be a table or nil");
            return;
        }
        const targetPos = {X: x, Y: y, Z: z};
        const [ret, err] = ObjectCreateAndFireTempWeaponToTarget(unit_table, weapon_name, targetPos, target_unit_table);
        if (!ret) {
            LoggerModule.error("UnitWeaponMododule.fire_with_temp_weapon", "create temp weapon failed: " + tostring(err));
            return;
        }
    }

    export function set_weapon_ammo_cnt(unit_table: SystemUnitTable, weapon_slot_id: number, weapon_ording: number, weapon_index: number, ammo_cnt: number): void {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitWeaponModule.set_weapon_ammo_cnt", "unit_table must be a table");
            return;
        }
        if (type(weapon_slot_id) !== "number") {
            LoggerModule.error("UnitWeaponModule.set_weapon_ammo_cnt", "weapon_slot_id must be a number");
            return;
        }
        if (type(weapon_ording) !== "number") {
            LoggerModule.error("UnitWeaponModule.set_weapon_ammo_cnt", "weapon_ording must be a number");
            return;
        }
        if (type(weapon_index) !== "number") {
            LoggerModule.error("UnitWeaponModule.set_weapon_ammo_cnt", "weapon_index must be a number");
            return;
        }
        if (type(ammo_cnt) !== "number") {
            LoggerModule.error("UnitWeaponModule.set_weapon_ammo_cnt", "ammo_cnt must be a number");
            return;
        }
        ObjectSetWeaponSetUpdateWeaponCurrentAmmoCount(unit_table, weapon_slot_id, weapon_ording, weapon_index, ammo_cnt);
    }

    export function get_weapon_ammo_cnt(unit_table: SystemUnitTable, weapon_slot_id: number, weapon_ording: number, weapon_index: number): number|nil {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitWeaponModule.get_weapon_ammo_cnt", "unit_table must be a table");
            return nil;
        }
        if (type(weapon_slot_id) !== "number") {
            LoggerModule.error("UnitWeaponModule.get_weapon_ammo_cnt", "weapon_slot_id must be a number");
            return nil;
        }
        if (type(weapon_ording) !== "number") {
            LoggerModule.error("UnitWeaponModule.get_weapon_ammo_cnt", "weapon_ording must be a number");
            return nil;
        }
        if (type(weapon_index) !== "number") {
            LoggerModule.error("UnitWeaponModule.get_weapon_ammo_cnt", "weapon_index must be a number");
            return nil;
        }
        return ObjectGetWeaponSetUpdateWeaponCurrentAmmoCount(unit_table, weapon_slot_id, weapon_ording, weapon_index);
    }

    export function get_weapon_max_ammo_cnt(unit_table: SystemUnitTable, weapon_slot_id: number, weapon_ording: number, weapon_index: number): number|nil {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitWeaponModule.get_weapon_max_ammo_cnt", "unit_table must be a table");
            return nil;
        }
        if (type(weapon_slot_id) !== "number") {
            LoggerModule.error("UnitWeaponModule.get_weapon_max_ammo_cnt", "weapon_slot_id must be a number");
            return nil;
        }
        if (type(weapon_ording) !== "number") {
            LoggerModule.error("UnitWeaponModule.get_weapon_max_ammo_cnt", "weapon_ording must be a number");
            return nil;
        }
        if (type(weapon_index) !== "number") {
            LoggerModule.error("UnitWeaponModule.get_weapon_max_ammo_cnt", "weapon_index must be a number");
            return nil;
        }
        return ObjectGetWeaponSetUpdateWeaponMaxAmmoCount(unit_table, weapon_slot_id, weapon_ording, weapon_index);
    }
}

// Preserve the original spelling used by older maps.
setglobal("UnitWeaponMododule", getglobal("UnitWeaponModule"));
