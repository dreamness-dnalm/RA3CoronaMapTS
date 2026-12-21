declare function rawget(owner: any, key: number): any;
export namespace ScoreBoardModule {
    export function set_visible(visible: boolean, player_name_list: PlayerEnum|PlayerEnum[]|nil): void {
        if (player_name_list !== nil && type(player_name_list) !== "table" && type(player_name_list) !== "string") {
            LoggerModule.error("ScoreBoardModule.set_visible", "player_name_list must be a table/string/nil");
            return;
        }
        let v = 0;
        if (visible) {
            v = 1;
        }
        if (player_name_list == nil) {
            exScoreBoardSetVisibility(v);
        } else if (type(player_name_list) == "string") {
            exScoreBoardSetVisibilityForPlayer(player_name_list, v);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("ScoreBoardModule.set_visible", "player_name_list element type error:" + type(player));
                } else {
                    exScoreBoardSetVisibilityForPlayer(player, v);
                }
            }
        }
    }

    export function set_title(text: string, player_name_list: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(text) !== "string") {
            LoggerModule.error("ScoreBoardModule.set_title", "text type error:" + type(text));
            return;
        }
        if (player_name_list == nil) {
            exScoreBoardSetTitle(text);
        } else if (type(player_name_list) == "string") {
            exScoreBoardSetTitleForPlayer(player_name_list, text);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("ScoreBoardModule.set_title", "player_name_list element type error:" + type(player));
                } else {
                    exScoreBoardSetTitleForPlayer(player, text);
                }
            }
        }
    }

    export function set_cell(text: string, row: number, col: number, player_name_list: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(text) !== "string") {
            LoggerModule.error("ScoreBoardModule.set_cell", "text type error:" + type(text));
            return;
        }
        if (type(row) !== "number") {
            LoggerModule.error("ScoreBoardModule.set_cell", "row type error:" + type(row));
            return;
        }
        if (type(col) !== "number") {
            LoggerModule.error("ScoreBoardModule.set_cell", "col type error:" + type(col));
            return;
        }
        if (player_name_list == nil) {
            exScoreBoardSetText(text, row, col);
        } else if (type(player_name_list) == "string") {
            exScoreBoardSetTextForPlayer(player_name_list, text, row, col);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("ScoreBoardModule.set_cell", "player_name_list element type error:" + type(player));
                } else {
                    exScoreBoardSetTextForPlayer(player, text, row, col);
                }
            }
        }
    }

    export function set_table_content(content_table: table, player_name_list: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(content_table) !== "table") {
            LoggerModule.error("ScoreBoardModule.set_table_content", "content_table type error:" + type(content_table));
            return;
        }
        // Native cell coordinates and raw Lua table keys are both one-based.
        for (let i = 1; i <= 7; i++) {
            const row = rawget(content_table, i);
            if (row !== nil && type(row) !== "table") {
                LoggerModule.error("ScoreBoardModule.set_table_content", "content_table element type error:" + type(row));
                return;
            }
            for (let j = 1; j <= 3; j++) {
                const cell = row == nil ? nil : rawget(row, j);
                const text = cell == nil ? "" : tostring(cell);
                ScoreBoardModule.set_cell(text, i, j, player_name_list);
            }
        }
    }

    export function clear(player_name_list: PlayerEnum|PlayerEnum[]|nil): void {
        ScoreBoardModule.set_table_content({}, player_name_list);
    }
}
