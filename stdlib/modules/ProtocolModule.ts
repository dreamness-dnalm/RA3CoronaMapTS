enum ProtocolAvailableEnum { Available = "Available", Disabled = "Disabled", Hidden = "Hidden" }
export namespace ProtocolModule {
    export function grant_protocol(player_name: PlayerEnum, protocol_name: ProtocolEnum): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("ProtocolModule.grant_protocol", "player_name must be a string");
        }
        if (type(protocol_name) !== "string") {
            LoggerModule.error("ProtocolModule.grant_protocol", "protocol_name must be a string");
        }
        ExecuteAction("PLAYER_GRANT_SPECIAL_POWER", protocol_name, player_name);
    }

    export function set_protocol_availability(player_name: PlayerEnum, protocol_name: ProtocolEnum, available: ProtocolAvailableEnum): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("ProtocolModule.set_protocol_availability", "player_name must be a string");
        }
        if (type(protocol_name) !== "string") {
            LoggerModule.error("ProtocolModule.set_protocol_availability", "protocol_name must be a string");
        }
        if (type(available) !== "string") {
            LoggerModule.error("ProtocolModule.set_protocol_availability", "available must be a string");
        }
        if (available !== ProtocolAvailableEnum.Available && available !== ProtocolAvailableEnum.Disabled && available !== ProtocolAvailableEnum.Hidden) {
            LoggerModule.error("ProtocolModule.set_protocol_availability", "available must be a valid ProtocolAvailableEnum");
        }
        ExecuteAction("PLAYER_SPECIAL_POWER_AVAILABILITY", player_name, protocol_name, available);
    }

    export function set_max_point(player_name: PlayerEnum, cnt: number): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("ProtocolModule.set_max_point", "player_name must be a string");
        }
        if (type(cnt) !== "number") {
            LoggerModule.error("ProtocolModule.set_max_point", "cnt must be a number");
        }
        ExecuteAction("PLAYER_SET_MAX_PLAYER_POWER_POINTS", player_name, cnt);
    }

    export function set_point(player_name: PlayerEnum, cnt: number): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("ProtocolModule.set_point", "player_name must be a string");
        }
        if (type(cnt) !== "number") {
            LoggerModule.error("ProtocolModule.set_point", "cnt must be a number");
        }
        ExecuteAction("PLAYER_SET_PLAYER_POWER_POINTS", player_name, cnt);
    }

    export function is_ready(player_name: PlayerEnum, protocol_name: ProtocolEnum): number|nil {
        if (type(player_name) !== "string") {
            LoggerModule.error("ProtocolModule.is_ready", "player_name must be a string");
        }
        if (type(protocol_name) !== "string") {
            LoggerModule.error("ProtocolModule.is_ready", "protocol_name must be a string");
        }
        return SpecialPowerModule.is_ready(player_name, protocol_name);
    }

    export function set_player_protocol_tech_faction(player_name: PlayerEnum, faction_name: FactionEnum): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("ProtocolModule.set_player_protocol_tech_faction", "player_name must be a string");
        }
        if (type(faction_name) !== "string") {
            LoggerModule.error("ProtocolModule.set_player_protocol_tech_faction", "faction_name must be a string");
        }
        exPlayerTechUnlockBaseTechForPlayer(player_name);
        if (faction_name == FactionEnum.ALLIED) {
            exPlayerTechChangeTechFaction(player_name, "PlayerTechStore_Allied");
        } else if (faction_name == FactionEnum.SOVIET) {
            exPlayerTechChangeTechFaction(player_name, "PlayerTechStore_Soviet");
        } else if (faction_name == FactionEnum.JAPAN) {
            exPlayerTechChangeTechFaction(player_name, "PlayerTechStore_Japan");
        } else if (faction_name == FactionEnum.CELESTIAL) {
            exPlayerTechChangeTechFaction(player_name, "PlayerTechStore_Neutral");
        }
    }

    export function unlock_rank_tech(player_name: PlayerEnum, level: number): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("ProtocolModule.unlock_rank_tech", "player_name must be a string");
        }
        if (type(level) !== "number") {
            LoggerModule.error("ProtocolModule.unlock_rank_tech", "level must be a number");
        }
        if (level < 2 || level > 10) {
            LoggerModule.error("ProtocolModule.unlock_rank_tech", "level must be in [2, 10]");
            return;
        }
        exUnlockPlayerGenericRankTech(player_name, level);
    }
}
