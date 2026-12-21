extend Unit {

    highlight_white_flash(seconds: number): void {
        if (type(seconds) !== "number") {
            LoggerModule.error("Unit:highlight_white_flash", "seconds must be a number");
        }
        UnitHighlightModule.unit_white_flash(this.unit_table, seconds);
    }

    highlight_flash(seconds: number): void {
        if (type(seconds) !== "number") {
            LoggerModule.error("Unit:highlight_flash", "seconds must be a number");
        }
        UnitHighlightModule.unit_flash(this.unit_table, seconds);
    }

    highlight_outline(outline_type: UnitOutlineTypeEnum): void {
        if (type(outline_type) !== "string") {
            LoggerModule.error("Unit:highlight_outline", "outline_type must be a string");
        }
        UnitHighlightModule.unit_outline(this.unit_table, outline_type);
    }

    highlight_tint_color(color: Color, pre_color_time: number, post_color_time: number, sustained_color_time: number, frequency: number, amplitude: number): void {
        UnitHighlightModule.unit_tint_color(this.id, color, pre_color_time, post_color_time, sustained_color_time, frequency, amplitude);
    }

    set_top_text(content: string, z_offset: number, color: Color, player_name_list: string|string[]|nil): void {
        UnitTopTextModule.set_or_update(this.id, content, z_offset, color.dec_value, player_name_list);
    }

    remove_top_text(): void {
        this.set_top_text("", 0, ColorEnum.WHITE, nil);
    }

    show_msg_box(msg: string, seconds: number, img: ButtonTextureEnum|nil): void {
        if (type(msg) !== "string") {
            LoggerModule.error("Unit:show_msg_box", "msg must be a string");
            return;
        }
        if (type(seconds) !== "number") {
            LoggerModule.error("Unit:show_msg_box", "seconds must be a number");
            return;
        }
        if (type(img) !== "nil" && type(img) !== "string") {
            LoggerModule.error("Unit:show_msg_box", "img must be a string or nil");
            return;
        }
        MsgBoxModule.show_msg_box_on_unit(this.unit_table, msg, seconds, img);
    }

    remove_msg_box(): void {
        MsgBoxModule.remove_msg_box_on_unit(this.unit_table);
    }

    show_float_int_number(value: number): void {
        UnitTopTextModule.show_float_int_number(this.id, value);
    }

    add_top_button(offset: number, player_list: string|string[]|nil): void {
        UnitTopButtonModule.add_button(this.id, offset, player_list);
    }

    remove_top_button(player_list: string|string[]|nil): void {
        UnitTopButtonModule.remove_button(this.id, player_list);
    }

    set_top_button_visible(visible: boolean, player_list: string|string[]|nil): void {
        UnitTopButtonModule.set_button_visible(this.id, visible, player_list);
    }
}
