declare function floor(n: number): number;
declare function ceil(n: number): number;
declare function abs(n: number): number;
declare function sin(n: number): number;
declare function cos(n: number): number;
declare function tan(n: number): number;
declare function asin(n: number): number;
declare function acos(n: number): number;
declare function atan(n: number): number;
declare function atan2(y: number, x: number): number;
declare function format(fmt: string, value: number): string;
declare function tonumber(text: string, base: number): number | nil;

export namespace MathUtil {
    export function sin(angle: number): number {
        return floor(sin(angle) * 10000000) / 10000000;
    }
    export function cos(angle: number): number {
        return floor(cos(angle) * 10000000) / 10000000;
    }
    export function tan(angle: number): number {
        return floor(tan(angle) * 10000000) / 10000000;
    }
    export function asin(value: number): number {
        return floor(asin(value) * 10000000) / 10000000;
    }
    export function acos(value: number): number {
        return floor(acos(value) * 10000000) / 10000000;
    }
    export function atan(value: number): number {
        return floor(atan(value) * 10000000) / 10000000;
    }
    export function atan2(y: number, x: number): number {
        return floor(atan2(y, x) * 10000000) / 10000000;
    }
    export function dec_to_hex(n: number): string {
        return format("%x", n);
    }
    export function hex_to_dec(hex: string): number | nil {
        return tonumber(hex, 16);
    }
    export function is_integer(n: number): boolean | nil {
        if (type(n) !== "number") { return nil; }
        if (n > 0) { return floor(n) === n; }
        return ceil(n) === n;
    }
    export function is_in_error_range(n: number, target: number, tolerate: number): boolean | nil {
        if (type(n) !== "number") {
            LoggerModule.error("MathUtil.is_in_error_range", "n should be a number");
            return nil;
        }
        if (type(target) !== "number") {
            LoggerModule.error("MathUtil.is_in_error_range", "target should be a number");
            return nil;
        }
        if (type(tolerate) !== "number") {
            LoggerModule.error("MathUtil.is_in_error_range", "tolerate should be a number");
            return nil;
        }
        return abs(n - target) < abs(tolerate);
    }
}
