interface WidgetState { auto_index: number; }
export namespace CustomTextModule {
    export let _meta: WidgetState = {auto_index: 1};
    export function get_auto_text_id(): number {
        const state = CustomTextModule._meta;
        state.auto_index++;
        return state.auto_index;
    }

    export function create_text(index: number|nil, content: string, x: number, y: number, color: Color, size: number, align_x: string, align_y: string, player_name?: PlayerEnum|nil): number|nil {
        if (type(index) !== "number" && index !== nil) {
            LoggerModule.error("CustomTextModule.create_text", "index should be a number or nil");
            return nil;
        }
        if (index == nil) {
            index = CustomTextModule.get_auto_text_id();
        }
        if (type(content) !== "string") {
            LoggerModule.error("CustomTextModule.create_text", "content should be a string");
            return nil;
        }
        if (type(x) !== "number") {
            LoggerModule.error("CustomTextModule.create_text", "x should be a number");
            return nil;
        }
        if (type(y) !== "number") {
            LoggerModule.error("CustomTextModule.create_text", "y should be a number");
            return nil;
        }
        if (type(color) !== "table") {
            LoggerModule.error("CustomTextModule.create_text", "color should be a table");
            return nil;
        }
        if (type(size) !== "number") {
            LoggerModule.error("CustomTextModule.create_text", "size should be a number");
            return nil;
        }
        if (type(align_x) !== "string") {
            LoggerModule.error("CustomTextModule.create_text", "align_x should be a string");
            return nil;
        }
        if (type(align_y) !== "string") {
            LoggerModule.error("CustomTextModule.create_text", "align_y should be a string");
            return nil;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error("CustomTextModule.create_text", "player_name should be a string or nil");
            return nil;
        }
        const config = {
            Index: index,
            Content: content,
            X: x,
            Y: y,
            Color: color.dec_value,
            Size: size,
            AlignX: align_x,
            AlignY: align_y
        };
        if (type(player_name) == "string") {
            exCreateCustomTextForPlayer(player_name, config);
        } else if (type(player_name) == "nil") {
            exCreateCustomText(config);
        } else {
            LoggerModule.error("CustomTextModule.create_text", "player_name type error:" + type(player_name));
            return nil;
        }
        return index;
    }

    export function update_text(index: number, content: string, player_name?: PlayerEnum|nil): void {
        if (type(index) !== "number") {
            LoggerModule.error("CustomTextModule.update_text", "index should be a number");
            return;
        }
        if (type(content) !== "string") {
            LoggerModule.error("CustomTextModule.update_text", "content should be a string");
            return;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error("CustomTextModule.update_text", "player_name should be a string or nil");
            return;
        }
        if (type(player_name) == "string") {
            exCustomTextUpdateTextForPlayer(player_name, index, content);
        } else if (type(player_name) == "nil") {
            exCustomTextUpdateText(index, content);
        } else {
            LoggerModule.error("CustomTextModule.update_text", "player_name type error:" + type(player_name));
            return;
        }
    }

    export function update_pos(index: number, x: number, y: number, align_x: string, align_y: string, player_name?: PlayerEnum|nil): void {
        if (type(index) !== "number") {
            LoggerModule.error("CustomTextModule.update_pos", "index should be a number");
            return;
        }
        if (type(x) !== "number") {
            LoggerModule.error("CustomTextModule.update_pos", "x should be a number");
            return;
        }
        if (type(y) !== "number") {
            LoggerModule.error("CustomTextModule.update_pos", "y should be a number");
            return;
        }
        if (type(align_x) !== "string") {
            LoggerModule.error("CustomTextModule.update_pos", "align_x should be a string");
            return;
        }
        if (type(align_y) !== "string") {
            LoggerModule.error("CustomTextModule.update_pos", "align_y should be a string");
            return;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error("CustomTextModule.update_pos", "player_name should be a string or nil");
            return;
        }
        if (type(player_name) == "nil") {
            exCustomTextUpdatePos(index, x, y, align_x, align_y);
        } else if (type(player_name) == "string") {
            exCustomTextUpdatePosForPlayer(player_name, index, x, y, align_x, align_y);
        } else {
            LoggerModule.error("CustomTextModule.update_pos", "player_name type error:" + type(player_name));
            return;
        }
    }

    export function update_visibility(index: number, visibility: boolean, player_name?: PlayerEnum|nil): void {
        if (type(index) !== "number") {
            LoggerModule.error("CustomTextModule.update_visibility", "index should be a number");
            return;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error("CustomTextModule.update_visibility", "player_name should be a string or nil");
            return;
        }
        let visibility_value = 0;
        if (visibility) {
            visibility_value = 1;
        }
        if (type(player_name) == "nil") {
            exCustomTextUpdateVisibility(index, visibility_value);
        } else if (type(player_name) == "string") {
            exCustomTextUpdateVisibilityForPlayer(player_name, index, visibility_value);
        } else {
            LoggerModule.error("CustomTextModule.update_visibility", "player_name type error:" + type(player_name));
            return;
        }
    }
}
