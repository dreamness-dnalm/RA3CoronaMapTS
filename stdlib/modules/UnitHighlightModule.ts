declare function ceil(n: number): number;
enum UnitOutlineTypeEnum { NONE="NONE", YELLOW="SELECTED", WHITE="HOVER_SELECT", RED="HOVER_ATTACK" }
export namespace UnitHighlightModule {
    export function unit_white_flash(unit_name_or_table: SystemUnitTable|string, seconds: number): void {
        if (type(unit_name_or_table) !== "table" && type(unit_name_or_table) !== "string") {
            LoggerModule.error("UnitHighlightModule.unit_white_flash", "unit_name_or_table should be table or string");
            return;
        }
        if (type(seconds) !== "number") {
            LoggerModule.error("UnitHighlightModule.unit_white_flash", "seconds should be number");
            return;
        }
        ExecuteAction("NAMED_FLASH_WHITE", unit_name_or_table, ceil(seconds));
    }

    export function unit_flash(unit_name_or_table: SystemUnitTable|string, seconds: number): void {
        if (type(unit_name_or_table) !== "table" && type(unit_name_or_table) !== "string") {
            LoggerModule.error("UnitHighlightModule.unit_flash", "unit_name_or_table should be table or string");
            return;
        }
        if (type(seconds) !== "number") {
            LoggerModule.error("UnitHighlightModule.unit_flash", "seconds should be number");
            return;
        }
        ExecuteAction("NAMED_FLASH", unit_name_or_table, ceil(seconds));
    }
    export function unit_outline(unit_name_or_table: SystemUnitTable|string, outline_type: UnitOutlineTypeEnum): void {
        if (type(unit_name_or_table) !== "table" && type(unit_name_or_table) !== "string") {
            LoggerModule.error("UnitHighlightModule.unit_outline", "unit_name_or_table should be table or string");
            return;
        }
        if (type(outline_type) !== "string") {
            LoggerModule.error("UnitHighlightModule.unit_outline", "outline_type should be string");
            return;
        }
        ExecuteAction("NAMED_OUTLINE", unit_name_or_table, outline_type);
    }

    export function unit_tint_color(object_id: number, color: Color, pre_color_time: number, post_color_time: number, sustained_color_time: number, frequency: number, amplitude: number): void {
        if (type(object_id) !== "number") {
            LoggerModule.error("UnitHighlightModule.unit_tint_color", "object_id should be number");
            return;
        }
        if (type(color) !== "table") {
            LoggerModule.error("UnitHighlightModule.unit_tint_color", "color should be table");
            return;
        }
        if (type(pre_color_time) !== "number") {
            LoggerModule.error("UnitHighlightModule.unit_tint_color", "pre_color_time should be number");
            return;
        }
        if (type(post_color_time) !== "number") {
            LoggerModule.error("UnitHighlightModule.unit_tint_color", "post_color_time should be number");
            return;
        }
        if (type(sustained_color_time) !== "number") {
            LoggerModule.error("UnitHighlightModule.unit_tint_color", "sustained_color_time should be number");
            return;
        }
        if (type(frequency) !== "number") {
            LoggerModule.error("UnitHighlightModule.unit_tint_color", "frequency should be number");
            return;
        }
        if (type(amplitude) !== "number") {
            LoggerModule.error("UnitHighlightModule.unit_tint_color", "amplitude should be number");
            return;
        }
        exObjectTintColor(object_id, color.r, color.g, color.b, pre_color_time, post_color_time, sustained_color_time, frequency, amplitude);
    }
}
