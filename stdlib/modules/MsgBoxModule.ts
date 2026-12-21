export namespace MsgBoxModule {
    export function show_msg_box_on_unit(unit_name_or_table: string|SystemUnitTable, key_map_str: string, seconds: number, img?: ButtonTextureEnum|nil): void {
        if (type(unit_name_or_table) !== "string" && type(unit_name_or_table) !== "table") {
            LoggerModule.error("MsgBoxModule.show_msg_box_on_unit", "unit_name_or_table must be a string or table");
        }
        if (type(key_map_str) !== "string") {
            LoggerModule.error("MsgBoxModule.show_msg_box_on_unit", "key_map_str must be a string");
        }
        if (type(seconds) !== "number") {
            LoggerModule.error("MsgBoxModule.show_msg_box_on_unit", "seconds must be a number");
        }
        if (type(img) !== "nil" && type(img) !== "string") {
            LoggerModule.error("MsgBoxModule.show_msg_box_on_unit", "img must be a string or nil");
        }
        let target_img = "";
        if (img !== nil) {
            target_img = img;
        }
        ExecuteAction("NAMED_SHOW_INFOBOX", unit_name_or_table, key_map_str, seconds, target_img);
    }

    export function remove_msg_box_on_unit(unit_name_or_table: string|SystemUnitTable): void {
        if (type(unit_name_or_table) !== "string" && type(unit_name_or_table) !== "table") {
            LoggerModule.error("MsgBoxModule.remove_msg_box_on_unit", "unit_name_or_table must be a string or table");
        }
        ExecuteAction("NAMED_REMOVE_INFOBOX", unit_name_or_table);
    }

    export function show_msg_caption(msg: string, seconds: number, player_name?: PlayerEnum|nil): void {
        if (type(msg) !== "string") {
            LoggerModule.error("infoBoxFuncs.showMsgCaption", "msg must be a string");
            return;
        }
        if (type(seconds) !== "number") {
            LoggerModule.error("infoBoxFuncs.showMsgCaption", "seconds must be a number");
            return;
        }
        if (type(player_name) !== "nil" && type(player_name) !== "string") {
            LoggerModule.error("infoBoxFuncs.showMsgCaption", "player_name must be a string or nil");
            return;
        }
        if (player_name !== nil) {
            exInfoBoxTopCenterShowForPlayer(player_name, msg, seconds);
        } else {
            ExecuteAction("SHOW_MILITARY_CAPTION", msg, seconds);
        }
    }
}
