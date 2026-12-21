export namespace UIModule {
    export function set_skill_ui_visible(visible: boolean): void {
        if (visible) {
            exAptShowObjectDetailsArea();
        } else {
            exAptHideObjectDetailsArea();
        }
    }

    export function set_protocol_button_visible(visible: boolean): void {
        if (visible) {
            exAptShowPlayerTechButton();
        } else {
            exAptHidePlayerTechButton();
        }
    }

    export function enable_input(enable: boolean): void {
        if (enable) {
            ExecuteAction("ENABLE_INPUT");
        } else {
            ExecuteAction("DISABLE_INPUT");
        }
    }

    export function show_unit_intro(thing: ThingEnum): void {
        ExecuteAction("SHOW_UNIT_INTRO", thing);
    }

    export function enable_coop_command_panel(enable: boolean): void {
        ExecuteAction("SET_COOP_AI_COMMAND_UI_ENABLED", GameModule.to_ra3_boolean(enable));
    }

    export function set_all_ui_visible(visible: boolean): void {
        if (visible) {
            ExecuteAction("SHOW_UI");
        } else {
            ExecuteAction("HIDE_UI");
        }
    }

    export function hide_top_right_ui_components(player_name_list: PlayerEnum|PlayerEnum[]|nil): void {
        if (player_name_list == nil) {
            exHideTopRightUIComponents();
        } else if (type(player_name_list) == "table") {
            for (const player of player_name_list) {
                if (type(player) !== "string") {
                    LoggerModule.warn("UIModule.hide_top_right_ui_components", "player_name_list element type error:" + type(player));
                } else {
                    exHideTopRightUIComponentsForPlayer(player);
                }
            }
        } else if (type(player_name_list) == "string") {
            exHideTopRightUIComponentsForPlayer(player_name_list);
        } else {
            LoggerModule.error("UIModule.hide_top_right_ui_components", "player_name_list type error:" + type(player_name_list));
        }
    }
}
