declare function ra3ts_new_Team(name: string): Team;

export namespace TeamHelper {
    export function get_team_from_name(name: string): Team | nil {
        if (type(name) !== "string") {
            LoggerModule.error("TeamHelper.get_team_from_name", "name must be a string");
            return nil;
        }
        return ra3ts_new_Team(name);
    }

    export function get_team_from_player_and_subname(player: Player, subname: string | nil): Team | nil {
        if (type(player) !== "table") {
            LoggerModule.error("TeamHelper.get_team_from_player_and_subname", "player must be a Player");
        }
        if (type(subname) !== "string" && subname !== nil) {
            LoggerModule.error("TeamHelper.get_team_from_player_and_subname", "subname must be a string or nil");
        }
        const name = tostring(player.name);
        return TeamHelper.get_team_from_name(name + "/" + (subname ?? ("team" + name)));
    }
}
