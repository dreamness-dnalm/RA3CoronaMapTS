export namespace TeamAttackModule {
    export function hunt(team_name: string): void {
        if (type(team_name) !== "string") {
            LoggerModule.error("TeamAttackModule.hunt", "team_name must be a string");
        }
        ExecuteAction("TEAM_HUNT", team_name);
    }

    export function attack_move_to_waypoint(team_name: string, waypoint_name: string): void {
        if (type(team_name) !== "string") {
            LoggerModule.error("TeamAttackModule.attack_move_to_waypoint", "team_name must be a string");
            return;
        }
        if (type(waypoint_name) !== "string") {
            LoggerModule.error("TeamAttackModule.attack_move_to_waypoint", "waypoint_name must be a string");
            return;
        }
        ExecuteAction("ATTACK_MOVE_TEAM_TO", team_name, waypoint_name);
    }
}
