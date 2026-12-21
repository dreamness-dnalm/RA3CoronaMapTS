enum KillPlayerMethodEnum {
    KILL_PLAYER_EVERYTHING = "kill_player_everything",
    SELL_PLAYER_EVERYTHING = "sell_player_everything"
}

export namespace WinAndFailedHelper {
    export function kill_player(player: PlayerEnum, method: KillPlayerMethodEnum | nil): void {
        if (type(player) !== "string") {
            LoggerModule.error("WinAndFailedHelper.kill_player", "player_name must be a string");
            return;
        }
        if (method !== nil && type(method) !== "string") {
            LoggerModule.error("WinAndFailedHelper.kill_player", "kill_player_method must be a string or nil");
            return;
        }
        if (method === nil || method === KillPlayerMethodEnum.KILL_PLAYER_EVERYTHING) {
            PlayerModule.kill_player_everything(player);
        } else if (method === KillPlayerMethodEnum.SELL_PLAYER_EVERYTHING) {
            PlayerModule.sell_player_everything(player);
        }
    }
}
