declare function setglobal(key: string, callback: function): void;
export namespace UnitTopButtonModule {
    export function add_button(unit_id: number, offset: number, player_list: string|string[]|nil): void {
        if (type(unit_id) !== "number") {
            LoggerModule.error("UnitTopButtonModule.add_button", "unit_id is not a number, unit_id=" + tostring(unit_id));
            return;
        }
        if (type(offset) !== "number") {
            LoggerModule.error("UnitTopButtonModule.add_button", "offset is not a number, offset=" + tostring(offset));
            return;
        }
        if (player_list == nil) {
            exObjectShowBtnAtTop(unit_id, offset);
        } else if (type(player_list) == "table") {
            for (const player of player_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("UnitTopButtonModule.add_button", "player_list element type error:" + type(player));
                } else {
                    exObjectShowBtnAtTopForPlayer(player, unit_id, offset);
                }
            }
        } else if (type(player_list) == "string") {
            exObjectShowBtnAtTopForPlayer(player_list, unit_id, offset);
        }
    }

    export function remove_button(unit_id: number, player_list: string|string[]|nil): void {
        if (type(unit_id) !== "number") {
            LoggerModule.error("UnitTopButtonModule.remove_button", "unit_id is not a number, unit_id=" + tostring(unit_id));
            return;
        }
        if (player_list == nil) {
            exObjectDeleteBtnAtTop(unit_id);
        } else if (type(player_list) == "table") {
            for (const player of player_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("UnitTopButtonModule.remove_button", "player_list element type error:" + type(player));
                } else {
                    exObjectDeleteBtnAtTopForPlayer(player, unit_id);
                }
            }
        } else if (type(player_list) == "string") {
            exObjectDeleteBtnAtTopForPlayer(player_list, unit_id);
        }
    }

    export function set_button_visible(unit_id: number, visible: boolean, player_list: string|string[]|nil): void {
        if (type(unit_id) !== "number") {
            LoggerModule.error("UnitTopButtonModule.set_button_visible", "unit_id is not a number, unit_id=" + tostring(unit_id));
            return;
        }
        let visible_value = 0;
        if (visible) {
            visible_value = 1;
        }
        if (player_list == nil) {
            exObjectChangeBtnAtTopVisibility(unit_id, visible_value);
        } else if (type(player_list) == "table") {
            for (const player of player_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("UnitTopButtonModule.set_button_visible", "player_list element type error:" + type(player));
                } else {
                    exObjectChangeBtnAtTopVisibilityForPlayer(player, unit_id, visible_value);
                }
            }
        } else if (type(player_list) == "string") {
            exObjectChangeBtnAtTopVisibilityForPlayer(player_list, unit_id, visible_value);
        }
    }

    export function register_button_click_callback(func: function): void {
        if (type(func) !== "function") {
            LoggerModule.error("UnitTopButtonModule.register_button_click_callback", "func is not a function, func=" + tostring(func));
            return;
        }
        setglobal("onUnitTopBtnClickEvent", func);
    }
}
