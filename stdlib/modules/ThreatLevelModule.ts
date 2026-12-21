export namespace ThreatLevelModule {
    export function get_threat_level(player_name: PlayerEnum): number {
        if (type(player_name) !== "string") {
            LoggerModule.error("ThreatLevelModule.get_threat_level", "player_name must be a string");
        }
        return ObjectGetRedAlertCurrentThreatLevel(player_name);
    }

    export function set_threat_level(player_name: PlayerEnum, level: number): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("ThreatLevelModule.set_threat_level", "player_name must be a string");
        }
        if (type(level) !== "number") {
            LoggerModule.error("ThreatLevelModule.set_threat_level", "level must be a number");
        }
        ObjectSetRedAlertCurrentThreatLevel(player_name, level);
    }
}
