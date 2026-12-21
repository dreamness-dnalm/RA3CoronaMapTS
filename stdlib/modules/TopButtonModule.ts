interface TopState { tmp_onCenterTopBtnClickEvent: function; }
declare function getglobal(key: string): TopState;
declare function setglobal(key: string, handler: function): void;
export namespace TopButtonModule {
    export function set_visible(visible: boolean, player_name_list?: PlayerEnum|PlayerEnum[]|nil): void {
        let visible_value = 0;
        if (visible) {
            visible_value = 1;
        }
        if (type(player_name_list) == "nil") {
            exCenterTopBtnsChangeVisibility(visible_value);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("TopButtonModule.set_visible", "player_name_list element type error:" + type(player));
                } else {
                    exCenterTopBtnsChangeVisibilityForPlayer(player, visible_value);
                }
            }
        } else if (type(player_name_list) == "string") {
            exCenterTopBtnsChangeVisibilityForPlayer(player_name_list, visible_value);
        } else {
            LoggerModule.error("TopButtonModule.set_visible", "player_name_list type error:" + type(player_name_list));
        }
    }

    export function add_or_update_button(pos_index: number, texture_name: string, content: string, player_name_list?: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(pos_index) !== "number") {
            LoggerModule.error("TopButtonModule.add_or_update_button", "pos_index type error:" + type(pos_index));
            return;
        }
        if (pos_index < 1 || pos_index > 6) {
            LoggerModule.error("TopButtonModule.add_or_update_button", "pos_index must be in [1, 6], pos_index=" + tostring(pos_index));
            return;
        }
        if (type(texture_name) !== "string") {
            LoggerModule.error("TopButtonModule.add_or_update_button", "texture_name type error:" + type(texture_name));
            return;
        }
        if (type(content) !== "string") {
            LoggerModule.error("TopButtonModule.add_or_update_button", "content type error:" + type(content));
            return;
        }
        if (player_name_list == nil) {
            exCenterTopBtnShow(pos_index, texture_name, content);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("TopButtonModule.add_or_update_button", "player_name_list element type error:" + type(player));
                } else {
                    exCenterTopBtnShowForPlayer(player, pos_index, texture_name, content);
                }
            }
        } else if (type(player_name_list) == "string") {
            exCenterTopBtnShowForPlayer(player_name_list, pos_index, texture_name, content);
        } else {
            LoggerModule.error("TopButtonModule.add_or_update_button", "player_name_list type error:" + type(player_name_list));
        }
    }

    export function set_button_visible(pos_index: number, visible: boolean, player_name_list?: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(pos_index) !== "number") {
            LoggerModule.error("TopButtonModule.set_button_visible", "pos_index type error:" + type(pos_index));
            return;
        }
        if (pos_index < 1 || pos_index > 6) {
            LoggerModule.error("TopButtonModule.set_button_visible", "pos_index must be in [1, 6], pos_index=" + tostring(pos_index));
            return;
        }
        let visible_value = 0;
        if (visible) {
            visible_value = 1;
        }
        if (type(player_name_list) == "nil") {
            exCenterTopBtnSetVisibility(pos_index, visible_value);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("TopButtonModule.set_button_visible", "player_name_list element type error:" + type(player));
                } else {
                    exCenterTopBtnSetVisibilityForPlayer(player, pos_index, visible_value);
                }
            }
        } else if (type(player_name_list) == "string") {
            exCenterTopBtnSetVisibilityForPlayer(player_name_list, pos_index, visible_value);
        } else {
            LoggerModule.error("TopButtonModule.set_button_visible", "player_name_list type error:" + type(player_name_list));
        }
    }

    export function set_button_highlight(pos_index: number, enabled: boolean, player_name_list?: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(pos_index) !== "number") {
            LoggerModule.error("TopButtonModule.set_button_highlight", "pos_index type error:" + type(pos_index));
            return;
        }
        if (pos_index < 1 || pos_index > 6) {
            LoggerModule.error("TopButtonModule.set_button_highlight", "pos_index must be in [1, 6], pos_index=" + tostring(pos_index));
            return;
        }
        let enabled_value = 0;
        if (enabled) {
            enabled_value = 1;
        }
        if (type(player_name_list) == "nil") {
            exCenterTopBtnToggleHighLight(pos_index, enabled_value);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("TopButtonModule.set_button_highlight", "player_name_list element type error:" + type(player));
                } else {
                    exCenterTopBtnToggleHighLightForPlayer(player, pos_index, enabled_value);
                }
            }
        } else if (type(player_name_list) == "string") {
            exCenterTopBtnToggleHighLightForPlayer(player_name_list, pos_index, enabled_value);
        } else {
            LoggerModule.error("TopButtonModule.set_button_highlight", "player_name_list type error:" + type(player_name_list));
        }
    }

    export function set_button_time_overlay_visible(pos_index: number, visible: boolean, player_name_list?: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(pos_index) !== "number") {
            LoggerModule.error("TopButtonModule.set_button_time_overlay_visible", "pos_index type error:" + type(pos_index));
            return;
        }
        if (pos_index < 1 || pos_index > 6) {
            LoggerModule.error("TopButtonModule.set_button_time_overlay_visible", "pos_index must be in [1, 6], pos_index=" + tostring(pos_index));
            return;
        }
        let visible_value = 0;
        if (visible) {
            visible_value = 1;
        }
        if (type(player_name_list) == "nil") {
            exCenterTopBtnSetTimerOverlayVisibility(pos_index, visible_value);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("TopButtonModule.set_button_time_overlay_visible", "player_name_list element type error:" + type(player));
                } else {
                    exCenterTopBtnSetTimerOverlayVisibilityForPlayer(player, pos_index, visible_value);
                }
            }
        } else if (type(player_name_list) == "string") {
            exCenterTopBtnSetTimerOverlayVisibilityForPlayer(player_name_list, pos_index, visible_value);
        } else {
            LoggerModule.error("TopButtonModule.set_button_time_overlay_visible", "player_name_list type error:" + type(player_name_list));
        }
    }

    export function set_button_time_overlay_value(pos_index: number, value: number, player_name_list?: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(pos_index) !== "number") {
            LoggerModule.error("TopButtonModule.set_button_time_overlay_value", "pos_index type error:" + type(pos_index));
            return;
        }
        if (pos_index < 1 || pos_index > 6) {
            LoggerModule.error("TopButtonModule.set_button_time_overlay_value", "pos_index must be in [1, 6], pos_index=" + tostring(pos_index));
            return;
        }
        if (type(value) !== "number") {
            LoggerModule.error("TopButtonModule.set_button_time_overlay_value", "value type error:" + type(value));
            return;
        }
        if (value < 0 || value > 99) {
            LoggerModule.error("TopButtonModule.set_button_time_overlay_value", "value must be in [0, 100], value=" + tostring(value));
            return;
        }
        if (type(player_name_list) == "nil") {
            exCenterTopBtnSetTimerOverlayValue(pos_index, value);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("TopButtonModule.set_button_time_overlay_value", "player_name_list element type error:" + type(player));
                } else {
                    exCenterTopBtnSetTimerOverlayValueForPlayer(player, pos_index, value);
                }
            }
        } else if (type(player_name_list) == "string") {
            exCenterTopBtnSetTimerOverlayValueForPlayer(player_name_list, pos_index, value);
        } else {
            LoggerModule.error("TopButtonModule.set_button_time_overlay_value", "player_name_list type error:" + type(player_name_list));
        }
    }

    export function set_button_hp_bar_visible(pos_index: number, visible: boolean, player_name_list?: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(pos_index) !== "number") {
            LoggerModule.error("TopButtonModule.set_button_hp_bar_visible", "pos_index type error:" + type(pos_index));
            return;
        }
        if (pos_index < 1 || pos_index > 6) {
            LoggerModule.error("TopButtonModule.set_button_hp_bar_visible", "pos_index must be in [1, 6], pos_index=" + tostring(pos_index));
            return;
        }
        let visible_value = 0;
        if (visible) {
            visible_value = 1;
        }
        if (type(player_name_list) == "nil") {
            exCenterTopBtnSetHealthBarVisibility(pos_index, visible_value);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("TopButtonModule.set_button_hp_bar_visible", "player_name_list element type error:" + type(player));
                } else {
                    exCenterTopBtnSetHealthBarVisibilityForPlayer(player, pos_index, visible_value);
                }
            }
        } else if (type(player_name_list) == "string") {
            exCenterTopBtnSetHealthBarVisibilityForPlayer(player_name_list, pos_index, visible_value);
        } else {
            LoggerModule.error("TopButtonModule.set_button_hp_bar_visible", "player_name_list type error:" + type(player_name_list));
        }
    }

    export function set_button_hp_bar_value(pos_index: number, value: number, player_name_list?: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(pos_index) !== "number") {
            LoggerModule.error("TopButtonModule.set_button_hp_var_value", "pos_index type error:" + type(pos_index));
            return;
        }
        if (pos_index < 1 || pos_index > 6) {
            LoggerModule.error("TopButtonModule.set_button_hp_var_value", "pos_index must be in [1, 6], pos_index=" + tostring(pos_index));
            return;
        }
        if (type(value) !== "number") {
            LoggerModule.error("TopButtonModule.set_button_hp_var_value", "value type error:" + type(value));
            return;
        }
        if (value < 0 || value > 100) {
            LoggerModule.error("TopButtonModule.set_button_hp_var_value", "value must be in [0, 100], value=" + tostring(value));
            return;
        }
        if (type(player_name_list) == "nil") {
            exCenterTopBtnSetHealthBarValue(pos_index, value);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("TopButtonModule.set_button_hp_var_value", "player_name_list element type error:" + type(player));
                } else {
                    exCenterTopBtnSetHealthBarValueForPlayer(player, pos_index, value);
                }
            }
        } else if (type(player_name_list) == "string") {
            exCenterTopBtnSetHealthBarValueForPlayer(player_name_list, pos_index, value);
        } else {
            LoggerModule.error("TopButtonModule.set_button_hp_var_value", "player_name_list type error:" + type(player_name_list));
        }
    }

    export function set_button_selected(pos_index: number, selected: boolean, player_name_list?: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(pos_index) !== "number") {
            LoggerModule.error("TopButtonModule.set_button_selected", "pos_index type error:" + type(pos_index));
            return;
        }
        if (pos_index < 1 || pos_index > 6) {
            LoggerModule.error("TopButtonModule.set_button_selected", "pos_index must be in [1, 6], pos_index=" + tostring(pos_index));
            return;
        }
        let selected_value = 0;
        if (selected) {
            selected_value = 1;
        }
        if (type(player_name_list) == "nil") {
            exCenterTopBtnSetSelected(pos_index, selected_value);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("TopButtonModule.set_button_selected", "player_name_list element type error:" + type(player));
                } else {
                    exCenterTopBtnSetSelectedForPlayer(player, pos_index, selected_value);
                }
            }
        } else if (type(player_name_list) == "string") {
            exCenterTopBtnSetSelectedForPlayer(player_name_list, pos_index, selected_value);
        } else {
            LoggerModule.error("TopButtonModule.set_button_selected", "player_name_list type error:" + type(player_name_list));
        }
    }

    export function set_button_enabled(pos_index: number, enabled: boolean, player_name_list?: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(pos_index) !== "number") {
            LoggerModule.error("TopButtonModule.set_button_enabled", "pos_index type error:" + type(pos_index));
            return;
        }
        if (pos_index < 1 || pos_index > 6) {
            LoggerModule.error("TopButtonModule.set_button_enabled", "pos_index must be in [1, 6], pos_index=" + tostring(pos_index));
            return;
        }
        let enabled_value = 0;
        if (enabled) {
            enabled_value = 1;
        }
        if (type(player_name_list) == "nil") {
            exCenterTopBtnSetEnable(pos_index, enabled_value);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("TopButtonModule.set_button_enabled", "player_name_list element type error:" + type(player));
                } else {
                    exCenterTopBtnSetEnableForPlayer(player, pos_index, enabled_value);
                }
            }
        } else if (type(player_name_list) == "string") {
            exCenterTopBtnSetEnableForPlayer(player_name_list, pos_index, enabled_value);
        } else {
            LoggerModule.error("TopButtonModule.set_button_enabled", "player_name_list type error:" + type(player_name_list));
        }
    }

    function onClick(player: string, index: number, shift: number): void {
        const state = getglobal("_meta");
        const callback = state.tmp_onCenterTopBtnClickEvent;
        callback(player, index, shift == 1 ? 1 : nil);
    }

    export function register_button_click_callback(func: function): void {
        if (type(func) !== "function") {
            LoggerModule.error("TopButtonModule.register_button_click_callback", "func type error:" + type(func));
            return;
        }
        const state = getglobal("_meta");
        state.tmp_onCenterTopBtnClickEvent = func;
        setglobal("onCenterTopBtnClickEvent", onClick);
    }
}
