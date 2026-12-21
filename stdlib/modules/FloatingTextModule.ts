export namespace FloatingTextModule {
    export function show_text_at_pos(text: string, x: number, y: number, z: number, color: Color, player_name_list: PlayerEnum[]|nil): void {
        if (type(text) !== "string") {
            LoggerModule.error("FloatingTextModule.show_text_at_pos", "text is not a string");
            return;
        }
        if (type(x) !== "number") {
            LoggerModule.error("FloatingTextModule.show_text_at_pos", "x is not a number");
            return;
        }
        if (type(y) !== "number") {
            LoggerModule.error("FloatingTextModule.show_text_at_pos", "y is not a number");
            return;
        }
        if (type(z) !== "number") {
            LoggerModule.error("FloatingTextModule.show_text_at_pos", "z is not a number");
            return;
        }
        if (type(color) !== "table") {
            LoggerModule.error("FloatingTextModule.show_text_at_pos", "color is not a table");
            return;
        }
        let color_dec = color.dec_value;
        if (player_name_list !== nil) {
            for (const player_name of player_name_list) {
                exShowTextAtPosForPlayer(player_name, text, x, y, z, color_dec);
            }
        } else {
            exShowTextAtPos(text, x, y, z, color_dec);
        }
    }
}
