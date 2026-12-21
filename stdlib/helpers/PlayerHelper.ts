declare function ra3ts_new_Player(name: PlayerEnum): Player;

export namespace PlayerHelper {
    export function get_player_from_name(name: PlayerEnum): Player {
        if (type(name) !== "string") {
            LoggerModule.error("PlayerHelper.get_player_from_name", "name must be a string");
        }
        return ra3ts_new_Player(name);
    }
}
