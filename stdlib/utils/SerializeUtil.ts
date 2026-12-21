declare function tag(value: any): number;
declare function next(owner: any, previous: any): [any,any];
declare function rawget(owner: any, key: any): any;
declare function rawset(owner: any, key: any, value: any): void;
declare function gsub(text: string, pattern: string, replacement: string): string;
declare function strlen(text: string): number;
declare function strsub(text: string, start: number, end: number): string;
declare function tonumber(text: string): number|nil;
interface Cursor { text: string; pos: number; size: number; valid: boolean; }

export namespace SerializeUtil {
    function encode(value: any, seen: table, depth: number): [string|nil,number|nil,string] {
        const kind = tag(value);
        if (kind == 1 || kind == 2 || kind == 6) { return [tostring(value), 1, ""]; }
        if (kind == 3) {
            let s = gsub(tostring(value), "\\", "\\\\");
            s = gsub(s, "\"", "\\\"");
            s = gsub(s, "\n", "\\n");
            s = gsub(s, "\r", "\\r");
            s = gsub(s, "\t", "\\t");
            return ["\"" + s + "\"", 1, ""];
        }
        if (kind !== 4) { return [nil, nil, "Unsupported tag: " + tostring(kind)]; }
        if (depth >= 32 || rawget(seen, value) !== nil) {
            return [nil, nil, "Cyclic table or nesting limit exceeded"];
        }
        rawset(seen, value, true);
        let result = "{";
        let previous: any = nil;
        while (true) {
            const [key, item] = next(value, previous);
            if (key === nil) { break; }
            const [k, keyOk, keyError] = encode(key, seen, depth + 1);
            const [v, valueOk, valueError] = encode(item, seen, depth + 1);
            if (k !== nil && v !== nil) {
                if (previous !== nil) { result = result + ","; }
                result = result + "[" + k + "]=" + v;
            } else { return [nil, nil, keyError + valueError]; }
            previous = key;
        }
        rawset(seen, value, nil);
        return [result + "}", 1, ""];
    }
    export function serialize(value: any): [string|nil,number|nil,string] {
        return encode(value, {}, 0);
    }

    // Accept the literal format written above. Never evaluate a save as Lua.
    function peek(c: Cursor): string { return strsub(c.text, c.pos, c.pos); }
    function take(c: Cursor, expected: string): boolean {
        if (peek(c) !== expected) { return false; }
        c.pos = c.pos + 1;
        return true;
    }
    function parse(c: Cursor, depth: number): any {
        if (take(c, "\"")) {
            let text = "";
            let start = c.pos;
            while (c.pos <= c.size) {
                const ch = peek(c);
                if (ch == "\"" || ch == "\\") {
                    text = text + strsub(c.text, start, c.pos - 1);
                    c.pos = c.pos + 1;
                    if (ch == "\"") { return text; }
                    const escaped = peek(c);
                    if (escaped == "n") { text = text + "\n"; }
                    else if (escaped == "r") { text = text + "\r"; }
                    else if (escaped == "t") { text = text + "\t"; }
                    else if (escaped == "\"" || escaped == "\\") { text = text + escaped; }
                    else { c.valid = false; return nil; }
                    start = c.pos + 1;
                }
                c.pos = c.pos + 1;
            }
            c.valid = false;
            return nil;
        }
        if (take(c, "{")) {
            const result: table = {};
            if (depth >= 32) { c.valid = false; return nil; }
            if (take(c, "}")) { return result; }
            while (take(c, "[")) {
                const key = parse(c, depth + 1);
                if (!c.valid || key === nil || !take(c, "]") || !take(c, "=")) { break; }
                const item = parse(c, depth + 1);
                if (!c.valid) { break; }
                rawset(result, key, item);
                if (take(c, "}")) { return result; }
                if (!take(c, ",")) { break; }
            }
            c.valid = false;
            return nil;
        }
        const offset = c.pos;
        while (c.pos <= c.size) {
            const token = peek(c);
            if (token == "]" || token == "," || token == "}") { break; }
            c.pos = c.pos + 1;
        }
        const literal = strsub(c.text, offset, c.pos - 1);
        if (literal == "true") { return true; }
        if (literal == "false") { return false; }
        if (literal == "nil") { return nil; }
        const numeric = tonumber(literal);
        if (numeric === nil) { c.valid = false; }
        return numeric;
    }
    export function deserialize(text: string): any {
        const c: Cursor = { text: text, pos: 1, size: strlen(text), valid: true };
        const value = parse(c, 0);
        if (c.valid && c.pos > c.size) { return value; }
        return nil;
    }
}
