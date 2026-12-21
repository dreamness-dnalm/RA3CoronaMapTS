declare function next(owner: table, previous: any): [any,any];
declare function getn(list: table): number;
declare function rawget(list: table, key: any): any;
declare function rawset(list: table, key: any, value: any): void;
declare function tinsert(list: table, item: any): void;

export namespace TableUtil {
    export function get_or_default(list: table, key: string|number, fallback: any): any {
        return rawget(list, key) ?? fallback;
    }
    export function arr_to_string(list: table): string {
        if (type(list) !== "table") { return tostring(list); }
        let text = "[";
        for (let i = 1; i <= getn(list); i++) { text = text + tostring(rawget(list, i)) + ","; }
        return text + "]";
    }
    export function dict_to_string(list: table): string {
        if (type(list) !== "table") { return tostring(list); }
        let text = "{";
        let previous: any = nil;
        while (true) {
            const [key, item] = next(list, previous);
            if (key === nil) { break; }
            text = text + tostring(key) + "=" + tostring(item) + ",";
            previous = key;
        }
        return text + "}";
    }
    export function to_string(list: table): string {
        if (type(list) !== "table") { return tostring(list); }
        return TableUtil.dict_to_string(list) + TableUtil.arr_to_string(list);
    }
    export function is_ele_in_array(list: table, item: any): number|nil {
        for (let i = 1; i <= getn(list); i++) {
            if (rawget(list, i) == item) { return 1; }
        }
        return nil;
    }
    export function array_shallow_copy(list: table): table {
        const result: table = {};
        for (let i = 1; i <= getn(list); i++) { rawset(result, i, rawget(list, i)); }
        return result;
    }
    export function dict_shallow_copy(list: table): table {
        const result: table = {};
        let previous: any = nil;
        while (true) {
            const [key, item] = next(list, previous);
            if (key === nil) { break; }
            rawset(result, key, item);
            previous = key;
        }
        return result;
    }
    export function make_array(item: any, count: number): table {
        const result: table = {};
        for (let i = 1; i <= count; i++) { tinsert(result, item); }
        return result;
    }
    export function merge_array(...lists: table[]): table {
        const result: table = {};
        for (const list of lists) {
            for (let i = 1; i <= getn(list); i++) { tinsert(result, rawget(list, i)); }
        }
        return result;
    }
    export function distinct(list: table): table {
        const result: table = {};
        for (let i = 1; i <= getn(list); i++) {
            const item = rawget(list, i);
            if (!TableUtil.is_ele_in_array(result, item)) { tinsert(result, item); }
        }
        return result;
    }
    export function __unpack(list: table, i: number = 1): [any,...any[]] {
        if (i > getn(list)) { return nil; }
        return [rawget(list, i), ...TableUtil.__unpack(list, i + 1)];
    }
    export function unpack(list: table): [any,...any[]] {
        return TableUtil.__unpack(list);
    }
}
