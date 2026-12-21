declare function setglobal(key: string, callback: function): void;
export namespace UpgradeModule {
    export function has_upgrade(player_name: string, upgrade_name: UpgradeEnum): boolean|nil {
        if (type(player_name) !== "string") {
            LoggerModule.error("UpgradeModule.has_upgrade", "player_name must be a string");
            return nil;
        }
        if (type(upgrade_name) !== "string") {
            LoggerModule.error("UpgradeModule.has_upgrade", "player_name must be a string");
            return nil;
        }
        const ret = EvaluateCondition("PLAYER_BUILT_UPGRADE", player_name, upgrade_name);
        return ret;
    }

    export function allow_upgrade(player_name: PlayerEnum, upgrade_name: UpgradeEnum, is_allow: boolean): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("UpgradeModule.allow_upgrade", "player_name must be a string");
        }
        if (type(upgrade_name) !== "string") {
            LoggerModule.error("UpgradeModule.allow_upgrade", "upgrade_name must be a string");
        }
        ExecuteAction("ALLOW_DISALLOW_ONE_UPGRADE", player_name, upgrade_name, GameModule.to_ra3_boolean(is_allow));
    }

    export function enable_upgrade(player_name: string, upgrade_name: UpgradeEnum, is_enable: boolean): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("UpgradeModule.enable_upgrade", "player_name must be a string");
        }
        if (type(upgrade_name) !== "string") {
            LoggerModule.error("UpgradeModule.enable_upgrade", "upgrade_name must be a string");
        }
        if (is_enable) {
            ExecuteAction("GIVE_PLAYER_UPGRADE", player_name, upgrade_name);
        } else {
            ExecuteAction("REMOVE_PLAYER_UPGRADE", player_name, upgrade_name);
        }
    }

    export function unit_enable_upgrade(unit_name_or_table: string|SystemUnitTable, upgrade_name: UpgradeEnum, is_enable: boolean): void {
        if (type(unit_name_or_table) !== "string" && type(unit_name_or_table) !== "table") {
            LoggerModule.error("UpgradeModule.unit_enable_upgrade", "unit_name_or_table must be a string or table");
        }
        if (type(upgrade_name) !== "string") {
            LoggerModule.error("UpgradeModule.unit_enable_upgrade", "upgrade_name must be a string");
        }
        if (is_enable) {
            ExecuteAction("NAMED_RECEIVE_UPGRADE", upgrade_name, unit_name_or_table);
        } else {
            ExecuteAction("NAMED_REMOVE_UPGRADE", upgrade_name, unit_name_or_table);
        }
    }

    export function unit_has_upgrade(unit_name_or_table: string|SystemUnitTable, upgrade_name: UpgradeEnum): number|nil {
        if (type(unit_name_or_table) !== "string" && type(unit_name_or_table) !== "table") {
            LoggerModule.error("UpgradeModule.unit_has_upgrade", "unitName must be a string or table");
        }
        if (type(upgrade_name) !== "string") {
            LoggerModule.error("UpgradeModule.unit_has_upgrade", "upgradeName must be a string");
        }
        return GameModule.from_ra3_boolean(EvaluateCondition("UNIT_HAS_UPGRADE", unit_name_or_table, upgrade_name));
    }

    export function enable_upgrade_complete_event(upgrade_name: string): void {
        if (type(upgrade_name) !== "string") {
            LoggerModule.error("UpgradeModule.enable_upgrade_complete_event", "upgrade_name must be a string");
        }
        exRegisterUpgradeCompleteEvent(upgrade_name);
    }

    export function register_upgrade_complete_callback(callback_func: function): void {
        if (type(callback_func) !== "function") {
            LoggerModule.error("UpgradeModule.register_upgrade_complete_callback", "callback_func must be a function");
        }
        setglobal("onPlayerUpgradeCompleteEvent", callback_func);
    }
}
