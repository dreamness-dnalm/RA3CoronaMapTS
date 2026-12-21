declare function setglobal(key: string, handler: function|nil): void;
interface WidgetState { auto_index: number; }
export namespace CustomButtonModule {
    export let _meta: WidgetState = {auto_index: 1};
    export function get_auto_button_id(): number {
        const state = CustomButtonModule._meta;
        state.auto_index++;
        return state.auto_index;
    }

    export function create(index: number, texture_name: string, desc: string, x: number, y: number, group_index: number|nil, align_x: string, align_y: string, player_name?: PlayerEnum|nil): number|nil {
        if (type(index) !== "number") {
            LoggerModule.error("CustomButtonModule.create", "index should be a number");
            return nil;
        }
        if (type(texture_name) !== "string") {
            LoggerModule.error("CustomButtonModule.create", "texture_name should be a string");
            return nil;
        }
        if (type(desc) !== "string") {
            LoggerModule.error("CustomButtonModule.create", "desc should be a string");
            return nil;
        }
        if (type(x) !== "number") {
            LoggerModule.error("CustomButtonModule.create", "x should be a number");
            return nil;
        }
        if (type(y) !== "number") {
            LoggerModule.error("CustomButtonModule.create", "y should be a number");
            return nil;
        }
        if (type(group_index) !== "number" && type(group_index) !== "nil") {
            LoggerModule.error("CustomButtonModule.create", "group_index should be a number, but got " + type(group_index));
            return nil;
        }
        if (type(align_x) !== "string") {
            LoggerModule.error("CustomButtonModule.create", "align_x should be a string");
            return nil;
        }
        if (type(align_y) !== "string") {
            LoggerModule.error("CustomButtonModule.create", "align_y should be a string");
            return nil;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error("CustomButtonModule.create", "player_name should be a string or nil");
            return nil;
        }
        const config = {
            Index: index,
            TextureName: texture_name,
            Desc: desc,
            X: x,
            Y: y,
            GroupIndex: group_index,
            AlignX: align_x,
            AlignY: align_y
        };
        if (type(player_name) == "string") {
            let button_id = exCreateCustomButtonForPlayer(player_name, config);
            if (button_id == 0) {
                LoggerModule.error("CustomButtonModule.create", "create custom button failed");
                return nil;
            }
            return button_id;
        } else if (type(player_name) == "nil") {
            let button_id = exCreateCustomButton(config);
            if (button_id == 0) {
                LoggerModule.error("CustomButtonModule.create", "create custom button failed");
                return nil;
            }
            return button_id;
        } else {
            LoggerModule.error("CustomButtonModule.create", "player_name type error:" + type(player_name));
            return nil;
        }
    }

    export function remove(index: number): void {
        if (type(index) !== "number") {
            LoggerModule.error("CustomButtonModule.remove", "index should be a number");
            return;
        }
        exCustomBtnRemove(index);
    }

    export function set_enable_highlight(index: number, enable: boolean, player_name?: PlayerEnum|nil): void {
        if (type(index) !== "number") {
            LoggerModule.error("CustomButtonModule.set_enable_highlight", "index should be a number");
            return;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error("CustomButtonModule.set_enable_highlight", "player_name should be a string or nil");
            return;
        }
        let enable_value = 0;
        if (enable) {
            enable_value = 1;
        }
        if (type(player_name) == "string") {
            exCustomBtnToggleHighLightForPlayer(player_name, index, enable_value);
        } else if (type(player_name) == "nil") {
            exCustomBtnToggleHighLight(index, enable_value);
        } else {
            LoggerModule.error("CustomButtonModule.set_enable_highlight", "player_name type error:" + type(player_name));
            return;
        }
    }

    export function set_timer_overlay_value(index: number, value: number, player_name?: PlayerEnum|nil): void {
        if (type(index) !== "number") {
            LoggerModule.error("CustomButtonModule.set_timer_overlay_value", "index should be a number");
            return;
        }
        if (type(value) !== "number") {
            LoggerModule.error("CustomButtonModule.set_timer_overlay_value", "value should be a number");
            return;
        }
        if (value < 0 || value > 99) {
            LoggerModule.error("CustomButtonModule.set_timer_overlay_value", "value should be between 0 and 99");
            return;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error("CustomButtonModule.set_timer_overlay_value", "player_name should be a string or nil");
            return;
        }
        if (type(player_name) == "nil") {
            exCustomBtnSetTimerOverlayValue(index, value);
        } else if (type(player_name) == "string") {
            exCustomBtnSetTimerOverlayValueForPlayer(player_name, index, value);
        } else {
            LoggerModule.error("CustomButtonModule.set_timer_overlay_value", "player_name type error:" + type(player_name));
            return;
        }
    }

    export function set_timer_overlay_visibility(index: number, visibility: boolean, player_name?: PlayerEnum|nil): void {
        if (type(index) !== "number") {
            LoggerModule.error("CustomButtonModule.set_timer_overlay_visibility", "index should be a number");
            return;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error("CustomButtonModule.set_timer_overlay_visibility", "player_name should be a string or nil");
            return;
        }
        let visibility_value = 0;
        if (visibility) {
            visibility_value = 1;
        }
        if (type(player_name) == "nil") {
            exCustomBtnSetTimerOverlayVisibility(index, visibility_value);
        } else if (type(player_name) == "string") {
            exCustomBtnSetTimerOverlayVisibilityForPlayer(player_name, index, visibility_value);
        } else {
            LoggerModule.error("CustomButtonModule.set_timer_overlay_visibility", "player_name type error:" + type(player_name));
            return;
        }
    }

    export function set_health_bar_value(index: number, value: number, player_name?: PlayerEnum|nil): void {
        if (type(index) !== "number") {
            LoggerModule.error("CustomButtonModule.set_health_bar_value", "index should be a number");
            return;
        }
        if (type(value) !== "number") {
            LoggerModule.error("CustomButtonModule.set_health_bar_value", "value should be a number");
            return;
        }
        if (value < 0 || value > 100) {
            LoggerModule.error("CustomButtonModule.set_health_bar_value", "value should be between 0 and 100");
            return;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error("CustomButtonModule.set_health_bar_value", "player_name should be a string or nil");
            return;
        }
        if (type(player_name) == "nil") {
            exCustomBtnSetHealthBarValue(index, value);
        } else if (type(player_name) == "string") {
            exCustomBtnSetHealthBarValueForPlayer(player_name, index, value);
        } else {
            LoggerModule.error("CustomButtonModule.set_health_bar_value", "player_name type error:" + type(player_name));
            return;
        }
    }

    export function set_health_bar_visibility(index: number, visibility: boolean, player_name?: PlayerEnum|nil): void {
        if (type(index) !== "number") {
            LoggerModule.error("CustomButtonModule.set_health_bar_visibility", "index should be a number");
            return;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error("CustomButtonModule.set_health_bar_visibility", "player_name should be a string or nil");
            return;
        }
        let visibility_value = 0;
        if (visibility) {
            visibility_value = 1;
        }
        if (type(player_name) == "nil") {
            exCustomBtnSetHealthBarVisibility(index, visibility_value);
        } else if (type(player_name) == "string") {
            exCustomBtnSetHealthBarVisibilityForPlayer(player_name, index, visibility_value);
        } else {
            LoggerModule.error("CustomButtonModule.set_health_bar_visibility", "player_name type error:" + type(player_name));
            return;
        }
    }

    export function set_visibility(index: number, visibility: boolean, player_name?: PlayerEnum|nil): void {
        if (type(index) !== "number") {
            LoggerModule.error("CustomButtonModule.set_visibility", "index should be a number");
            return;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error("CustomButtonModule.set_visibility", "player_name should be a string or nil");
            return;
        }
        let visibility_value = 0;
        if (visibility) {
            visibility_value = 1;
        }
        if (type(player_name) == "nil") {
            exCustomBtnSetVisibility(index, visibility_value);
        } else if (type(player_name) == "string") {
            exCustomBtnSetVisibilityForPlayer(player_name, index, visibility_value);
        } else {
            LoggerModule.error("CustomButtonModule.set_visibility", "player_name type error:" + type(player_name));
            return;
        }
    }

    export function set_selected(index: number, selected: boolean, player_name?: PlayerEnum|nil): void {
        if (type(index) !== "number") {
            LoggerModule.error("CustomButtonModule.set_selected", "index should be a number");
            return;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error("CustomButtonModule.set_selected", "player_name should be a string or nil");
            return;
        }
        let selected_value = 0;
        if (selected) {
            selected_value = 1;
        }
        if (type(player_name) == "nil") {
            exCustomBtnSetSelected(index, selected_value);
        } else if (type(player_name) == "string") {
            exCustomBtnSetSelectedForPlayer(player_name, index, selected_value);
        } else {
            LoggerModule.error("CustomButtonModule.set_selected", "player_name type error:" + type(player_name));
            return;
        }
    }

    export function set_enable(index: number, enable: boolean, player_name?: PlayerEnum|nil): void {
        if (type(index) !== "number") {
            LoggerModule.error("CustomButtonModule.set_enable", "index should be a number");
            return;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error("CustomButtonModule.set_enable", "player_name should be a string or nil");
            return;
        }
        let enable_value = 0;
        if (enable) {
            enable_value = 1;
        }
        if (type(player_name) == "nil") {
            exCustomBtnSetEnable(index, enable_value);
        } else if (type(player_name) == "string") {
            exCustomBtnSetEnableForPlayer(player_name, index, enable_value);
        } else {
            LoggerModule.error("CustomButtonModule.set_enable", "player_name type error:" + type(player_name));
            return;
        }
    }

    export function register_click_event(func: function|nil): void {
        if (type(func) !== "function" && func !== nil) {
            LoggerModule.error("CustomButtonModule.register_click_event", "func should be a function or nil");
            return;
        }
        if (func !== nil) {
            setglobal("onCustomBtnClickEvent", (player: string, index: number, left: number) => {
                func(player, index, left == 1);
            });
        } else {
            setglobal("onCustomBtnClickEvent", nil);
        }
    }
}
