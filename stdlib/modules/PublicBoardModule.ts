export namespace PublicBoardModule {
    export function show_text(text: string, duration: number, player_name_list: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(text) !== "string") {
            LoggerModule.error("PublicBoardModule.show_text", "text type error:" + type(text));
            return;
        }
        if (type(duration) !== "number") {
            LoggerModule.error("PublicBoardModule.show_text", "duration type error:" + type(duration));
            return;
        }
        if (duration < 0 || duration > 30) {
            LoggerModule.error("PublicBoardModule.show_text", "duration must be in [0, 30], duration=" + tostring(duration));
            return;
        }
        if (player_name_list == nil) {
            exAddTextToPublicBoard(text, duration);
        } else if (type(player_name_list) == "table") {
            for (const player_name of player_name_list) {
                if (type(player_name) !== "string") {
                    LoggerModule.warn("PublicBoardModule.show_text", "player_name_list element type error:" + type(player_name));
                } else {
                    exAddTextToPublicBoardForPlayer(player_name, text, duration);
                }
            }
        } else if (type(player_name_list) == "string") {
            exAddTextToPublicBoardForPlayer(player_name_list, text, duration);
        } else {
            LoggerModule.error("PublicBoardModule.show_text", "player_name_list type error:" + type(player_name_list));
        }
    }

    export function set_color(color: Color): void {
        if (type(color) !== "table") {
            LoggerModule.error("PublicBoardModule.set_color", "color type error:" + type(color));
            return;
        }
        exSetPublicBoardColor(color.dec_value);
    }
}
