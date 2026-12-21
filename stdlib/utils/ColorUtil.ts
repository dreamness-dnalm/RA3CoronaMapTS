declare function max(a: number, b: number, c: number): number;
declare function min(a: number, b: number, c: number): number;
declare function floor(x: number): number;
interface Color {
    r: number; g: number; b: number;
    hex_value: string; dec_value: number; name: string|nil;
}

export namespace ColorUtil {
    export function __to_color_name(r: number, g: number, b: number): string|nil {
        let red = r / 255;
        let green = g / 255;
        let blue = b / 255;
        let maxValue = max(red, green, blue);
        let minValue = min(red, green, blue);
        let lightness = (maxValue + minValue) / 2;
        if (lightness < 0.1) {
            return "黑色";
        } else if (lightness > 0.95) {
            return "白色";
        } else if (maxValue == minValue) {
            return "灰色";
        }
        let d = maxValue - minValue;
        let saturation = 0;
        if (lightness > 0.5) {
            saturation = d / (2 - maxValue - minValue);
        } else {
            saturation = d / (maxValue + minValue);
        }
        if (saturation < 0.1) {
            return "灰色";
        }
        let hue = 0;
        if (maxValue == red) {
            hue = (green - blue) / d;
        } else if (maxValue == green) {
            hue = (blue - red) / d + 2;
        } else if (maxValue == blue) {
            hue = (red - green) / d + 4;
        }
        if (hue < 0) {
            hue = hue + 6;
        }
        hue = hue * 60;
        if (hue < 20 || hue >= 330) {
            return "红色";
        } else if (hue < 45) {
            return "橙色";
        } else if (hue < 75) {
            return "黄色";
        } else if (hue < 160) {
            return "绿色";
        } else if (hue < 200) {
            return "青色";
        } else if (hue < 270) {
            return "蓝色";
        } else if (hue < 300) {
            return "紫色";
        } else if (hue < 330) {
            return "粉色";
        }
        return nil;
    }

    export function is_color_equal(color1: Color, color2: Color): boolean {
        return color1.hex_value == color2.hex_value;
    }

    export function get_color_from_rgb(r: number, g: number, b: number): Color {
        const hex = StringUtil.LPad(MathUtil.dec_to_hex(r), 2, "0")
            + StringUtil.LPad(MathUtil.dec_to_hex(g), 2, "0")
            + StringUtil.LPad(MathUtil.dec_to_hex(b), 2, "0");
        return {r: r, g: g, b: b, hex_value: hex, dec_value: MathUtil.hex_to_dec(hex) ?? 0,
            name: ColorUtil.__to_color_name(r, g, b)};
    }

    export function get_color_from_hex(hex_value: string): Color|nil {
        const value = MathUtil.hex_to_dec(hex_value);
        if (value !== nil) {
            const r = floor(value / 65536);
            const g = floor((value % 65536) / 256);
            const b = value % 256;
            return {r: r, g: g, b: b, hex_value: hex_value, dec_value: value,
                name: ColorUtil.__to_color_name(r, g, b)};
        }
        return nil;
    }
}

export namespace ColorEnum {
    export let RED: Color = ColorUtil.get_color_from_rgb(255, 0, 0);
    export let GREEN: Color = ColorUtil.get_color_from_rgb(0, 255, 0);
    export let BLUE: Color = ColorUtil.get_color_from_rgb(0, 0, 255);
    export let YELLOW: Color = ColorUtil.get_color_from_rgb(255, 255, 0);
    export let PURPLE: Color = ColorUtil.get_color_from_rgb(255, 0, 255);
    export let CYAN: Color = ColorUtil.get_color_from_rgb(0, 255, 255);
    export let WHITE: Color = ColorUtil.get_color_from_rgb(255, 255, 255);
    export let BLACK: Color = ColorUtil.get_color_from_rgb(0, 0, 0);
    export let ORANGE: Color = ColorUtil.get_color_from_rgb(255, 165, 0);
    export let GRAY: Color = ColorUtil.get_color_from_rgb(128, 128, 128);
    export let LIGHT_GRAY: Color = ColorUtil.get_color_from_rgb(192, 192, 192);
    export let DARK_GRAY: Color = ColorUtil.get_color_from_rgb(64, 64, 64);
    export let BROWN: Color = ColorUtil.get_color_from_rgb(165, 42, 42);
    export let PINK: Color = ColorUtil.get_color_from_rgb(255, 192, 203);
    export let LIGHT_BLUE: Color = ColorUtil.get_color_from_rgb(173, 216, 230);
    export let LIGHT_GREEN: Color = ColorUtil.get_color_from_rgb(144, 238, 144);
    export let LIGHT_YELLOW: Color = ColorUtil.get_color_from_rgb(255, 255, 224);
    export let LIGHT_PURPLE: Color = ColorUtil.get_color_from_rgb(221, 160, 221);
    export let LIGHT_CYAN: Color = ColorUtil.get_color_from_rgb(224, 255, 255);
    export let LIGHT_ORANGE: Color = ColorUtil.get_color_from_rgb(255, 218, 185);
    export let LIGHT_BROWN: Color = ColorUtil.get_color_from_rgb(210, 180, 140);
    export let LIGHT_PINK: Color = ColorUtil.get_color_from_rgb(255, 182, 193);
    export let DARK_RED: Color = ColorUtil.get_color_from_rgb(139, 0, 0);
    export let DARK_GREEN: Color = ColorUtil.get_color_from_rgb(0, 100, 0);
    export let DARK_BLUE: Color = ColorUtil.get_color_from_rgb(0, 0, 139);
    export let DARK_YELLOW: Color = ColorUtil.get_color_from_rgb(139, 139, 0);
    export let DARK_PURPLE: Color = ColorUtil.get_color_from_rgb(139, 0, 139);
    export let DARK_CYAN: Color = ColorUtil.get_color_from_rgb(0, 139, 139);
    export let DARK_ORANGE: Color = ColorUtil.get_color_from_rgb(255, 140, 0);
    export let DARK_BROWN: Color = ColorUtil.get_color_from_rgb(139, 69, 19);
    export let DARK_PINK: Color = ColorUtil.get_color_from_rgb(255, 20, 147);
    export let PLYAER_COLOR_YELLOW: Color = ColorUtil.get_color_from_rgb(237, 231, 47);
}
