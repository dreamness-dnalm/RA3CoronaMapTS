declare function setglobal(key: string, handler: function|nil): void;
interface DialogState { auto_index: number; }

export namespace DialogModule {
    export let _meta: DialogState = {auto_index: 1};

    export function get_auto_dialog_id(): number {
        const state = DialogModule._meta;
        state.auto_index++;
        return state.auto_index;
    }

    export function show_choice_dialog(dialog_id: number, title: string, button_contents: string[], player_name_list: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(player_name_list) !== "table" && player_name_list !== nil && type(player_name_list) !== "string") {
            LoggerModule.error("DialogModule.show_choice_dialog", "player_name_list type error:" + type(player_name_list));
            return;
        }
        if (type(dialog_id) !== "number") {
            LoggerModule.error("DialogModule.show_choice_dialog", "dialog_id type error:" + type(dialog_id));
            return;
        }
        if (type(title) !== "string") {
            LoggerModule.error("DialogModule.show_choice_dialog", "title type error:" + type(title));
            return;
        }
        if (type(button_contents) !== "table") {
            LoggerModule.error("DialogModule.show_choice_dialog", "button_contents type error:" + type(button_contents));
            return;
        }
        const btn1 = button_contents[0] ?? "";
        const btn2 = button_contents[1] ?? "";
        const btn3 = button_contents[2] ?? "";
        const btn4 = button_contents[3] ?? "";
        const btn5 = button_contents[4] ?? "";
        const btn6 = button_contents[5] ?? "";
        const btn7 = button_contents[6] ?? "";
        if (player_name_list == nil) {
            exShowCustomBtnChoiceDialog(dialog_id, title, btn1, btn2, btn3, btn4, btn5, btn6, btn7);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("DialogModule.show_choice_dialog", "player_name_list element type error:" + type(player));
                } else {
                    exShowCustomBtnChoiceDialogForPlayer(player, dialog_id, title, btn1, btn2, btn3, btn4, btn5, btn6, btn7);
                }
            }
        } else if (type(player_name_list) == "string") {
            exShowCustomBtnChoiceDialogForPlayer(player_name_list, dialog_id, title, btn1, btn2, btn3, btn4, btn5, btn6, btn7);
        }
    }

    export function hide_choice_dialog(player_name_list: PlayerEnum|PlayerEnum[]|nil): void {
        if (player_name_list == nil) {
            exHideCustomBtnChoiceDialog();
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("DialogModule.hide_dialog", "player_name_list element type error:" + type(player));
                } else {
                    exHideCustomBtnChoiceDialogForPlayer(player);
                }
            }
        } else if (type(player_name_list) == "string") {
            exHideCustomBtnChoiceDialogForPlayer(player_name_list);
        } else {
            LoggerModule.error("DialogModule.hide_dialog", "player_name type error:" + type(player_name_list));
        }
    }

    export function show_long_text_dialog(dialog_id: number, content: string, button_contents: string[], player_name_list: PlayerEnum|PlayerEnum[]|nil): void {
        if (type(player_name_list) !== "string" && player_name_list !== nil && type(player_name_list) !== "table") {
            LoggerModule.error("DialogModule.show_long_text_dialog", "player_name type error:" + type(player_name_list));
            return;
        }
        if (type(dialog_id) !== "number") {
            LoggerModule.error("DialogModule.show_long_text_dialog", "dialog_id type error:" + type(dialog_id));
            return;
        }
        if (type(content) !== "string") {
            LoggerModule.error("DialogModule.show_long_text_dialog", "content type error:" + type(content));
            return;
        }
        if (type(button_contents) !== "table") {
            LoggerModule.error("DialogModule.show_long_text_dialog", "button_contents type error:" + type(button_contents));
            return;
        }
        const btn1 = button_contents[0] ?? "";
        const btn2 = button_contents[1] ?? "";
        const btn3 = button_contents[2] ?? "";
        if (player_name_list == nil) {
            exShowLongTextDialog(dialog_id, content, btn1, btn2, btn3);
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("DialogModule.show_long_text_dialog", "player_name_list element type error:" + type(player));
                } else {
                    exShowLongTextDialogForPlayer(player, dialog_id, content, btn1, btn2, btn3);
                }
            }
        } else if (type(player_name_list) == "string") {
            exShowLongTextDialogForPlayer(player_name_list, dialog_id, content, btn1, btn2, btn3);
        }
    }

    export function hide_long_text_dialog(player_name_list: PlayerEnum|PlayerEnum[]|nil): void {
        if (player_name_list == nil) {
            exHideLongTextDialog();
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("DialogModule.hide_long_text_dialog", "player_name_list element type error:" + type(player));
                } else {
                    exHideLongTextDialogForPlayer(player);
                }
            }
        } else if (type(player_name_list) == "string") {
            exHideLongTextDialogForPlayer(player_name_list);
        } else {
            LoggerModule.error("DialogModule.hide_long_text_dialog", "player_name type error:" + type(player_name_list));
        }
    }

    export function register_dialog_click_listener(func: function|nil): void {
        if (type(func) !== "function" && func !== nil) {
            LoggerModule.error("DialogModule.register_dialog_click_listener", "func type error:" + type(func));
            return;
        }
        setglobal("onUserBtnChoiceDialogEvent", func);
        setglobal("onUserLongTextDialogEvent", func);
    }
}
