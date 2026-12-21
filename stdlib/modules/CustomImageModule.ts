export namespace CustomImageModule {
    export function get_auto_image_id(): number {
        return CustomButtonModule.get_auto_button_id();
    }

    function imageResult(id: number|nil, problem: string|nil): [number|nil, string|nil] {
        if (id == 0 || problem !== nil) {
            LoggerModule.error("CustomImageModule.create", "create custom image failed: " + tostring(problem));
        }
        return [id, problem];
    }

    export function create(index: number, texture_name: string|number, x: number, y: number, group_index: number|nil, align_x: string, align_y: string, size_x: number, size_y: number, player_name?: PlayerEnum|nil): [number|nil,string|nil] {
        let position = "CustomImageModule.create";
        if (type(index) !== "number") {
            LoggerModule.error(position, "index should be a number");
            return [nil, nil];
        }
        if (type(texture_name) !== "string" && type(texture_name) !== "number") {
            LoggerModule.error(position, "texture_name should be a string or packed texture ID");
            return [nil, nil];
        }
        if (type(x) !== "number") {
            LoggerModule.error(position, "x should be a number");
            return [nil, nil];
        }
        if (type(y) !== "number") {
            LoggerModule.error(position, "y should be a number");
            return [nil, nil];
        }
        if (type(group_index) !== "number" && type(group_index) !== "nil") {
            LoggerModule.error(position, "group_index should be a number or nil");
            return [nil, nil];
        }
        if (type(align_x) !== "string") {
            LoggerModule.error(position, "align_x should be a string");
            return [nil, nil];
        }
        if (type(align_y) !== "string") {
            LoggerModule.error(position, "align_y should be a string");
            return [nil, nil];
        }
        if (type(size_x) !== "number") {
            LoggerModule.error(position, "size_x should be a number");
            return [nil, nil];
        }
        if (type(size_y) !== "number") {
            LoggerModule.error(position, "size_y should be a number");
            return [nil, nil];
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error(position, "player_name should be a string or nil");
            return [nil, nil];
        }
        const config = {
            Index: index,
            TextureName: texture_name,
            X: x,
            Y: y,
            GroupIndex: group_index,
            AlignX: align_x,
            AlignY: align_y,
            SizeX: size_x,
            SizeY: size_y
        };
        if (player_name !== nil) {
            const [id, problem] = exCreateCustomImageForPlayer(player_name, config);
            return imageResult(id, problem);
        }
        const [id, problem] = exCreateCustomImage(config);
        return imageResult(id, problem);
    }

    export function remove(index: number): void {
        if (type(index) !== "number") {
            LoggerModule.error("CustomImageModule.remove", "index should be a number");
            return;
        }
        exCustomBtnRemove(index);
    }

    export function set_visibility(index: number, visibility: boolean, player_name?: PlayerEnum|nil): void {
        let position = "CustomImageModule.set_visibility";
        if (type(index) !== "number") {
            LoggerModule.error(position, "index should be a number");
            return;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error(position, "player_name should be a string or nil");
            return;
        }
        let value = 0;
        if (visibility) {
            value = 1;
        }
        if (type(player_name) == "string") {
            exCustomBtnSetVisibilityForPlayer(player_name, index, value);
        } else {
            exCustomBtnSetVisibility(index, value);
        }
    }

    export function set_enable(index: number, enable: boolean, player_name?: PlayerEnum|nil): void {
        let position = "CustomImageModule.set_enable";
        if (type(index) !== "number") {
            LoggerModule.error(position, "index should be a number");
            return;
        }
        if (type(player_name) !== "string" && type(player_name) !== "nil") {
            LoggerModule.error(position, "player_name should be a string or nil");
            return;
        }
        let value = 0;
        if (enable) {
            value = 1;
        }
        if (type(player_name) == "string") {
            exCustomBtnSetEnableForPlayer(player_name, index, value);
        } else {
            exCustomBtnSetEnable(index, value);
        }
    }
}
