enum TeamEnum {
    Player_1 = "Player_1/teamPlayer_1",
    Player_2 = "Player_2/teamPlayer_2",
    Player_3 = "Player_3/teamPlayer_3",
    Player_4 = "Player_4/teamPlayer_4",
    Player_5 = "Player_5/teamPlayer_5",
    Player_6 = "Player_6/teamPlayer_6",
    Player_7 = "Player_7/teamPlayer_7",
    Player_8 = "Player_8/teamPlayer_8",
    PlyrCivilian = "PlyrCivilian/teamPlyrCivilian",
    SkirmishAllies = "SkirmishAllies/teamSkirmishAllies",
    SkirmishCivilian = "SkirmishCivilian/teamSkirmishCivilian",
    SkirmishJapan = "SkirmishJapan/teamSkirmishJapan"
}

export namespace TeamModule {
    export function from_player_name(player_name: PlayerEnum): string|nil {
        if (type(player_name) !== "string") {
            LoggerModule.error("TeamModule.from_player_name", "player_name must be a string");
            return nil;
        }
        return player_name + "/team" + player_name;
    }

    export function get_members(team_name: TeamEnum|string): [table|nil, number] {
        if (type(team_name) !== "string") {
            LoggerModule.error("TeamModule.get_members", "team_name must be a string");
            return [nil, 0];
        }
        return exTeamGetMembers(team_name);
    }
}
