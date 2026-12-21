enum AllegianceEnum { ENEMY="Enemy", NEUTRAL="Neutral", FRIEND="Friend" }
export namespace AllegianceModule {
    export function set_allegiance_single_way(player_name1: PlayerEnum, player_name2: PlayerEnum, allegiance: AllegianceEnum): void {
        if (type(player_name1) !== "string") {
            LoggerModule.error("AllegianceModule.set_allegiance_single_way", "player_name1 must be a string");
            return;
        }
        if (type(player_name2) !== "string") {
            LoggerModule.error("AllegianceModule.set_allegiance_single_way", "player_name2 must be a string");
            return;
        }
        if (type(allegiance) !== "string") {
            LoggerModule.error("AllegianceModule.set_allegiance_single_way", "allegiance must be a string");
            return;
        }
        ExecuteAction("PLAYER_RELATES_PLAYER", player_name1, player_name2, allegiance);
    }

    export function set_allegiance_both_way(player_name1: PlayerEnum, player_name2: PlayerEnum, allegiance: AllegianceEnum): void {
        if (type(player_name1) !== "string") {
            LoggerModule.error("AllegianceModule.set_allegiance_both_way", "player_name1 must be a string");
            return;
        }
        if (type(player_name2) !== "string") {
            LoggerModule.error("AllegianceModule.set_allegiance_both_way", "player_name2 must be a string");
            return;
        }
        if (type(allegiance) !== "string") {
            LoggerModule.error("AllegianceModule.set_allegiance_both_way", "allegiance must be a string");
            return;
        }
        AllegianceModule.set_allegiance_single_way(player_name1, player_name2, allegiance);
        AllegianceModule.set_allegiance_single_way(player_name2, player_name1, allegiance);
    }

    export function get_player_relation(player_name1: PlayerEnum, player_name2: PlayerEnum): AllegianceEnum|nil {
        let ret = exPlayerGetRelationShip(player_name1, player_name2);
        if (ret == 0) {
            return AllegianceEnum.ENEMY;
        } else if (ret == 1) {
            return AllegianceEnum.NEUTRAL;
        } else if (ret == 2) {
            return AllegianceEnum.FRIEND;
        } else {
            LoggerModule.error("AllegianceModule.get_player_relation", "invalid player relation");
            return nil;
        }
    }
}
