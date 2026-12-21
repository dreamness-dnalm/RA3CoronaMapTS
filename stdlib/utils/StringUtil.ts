declare function strlen(text: string): number;
declare function strsub(text: string, begin: number, end: number): string;
declare function strfind(text: string, sep: string, start: number, plain: number): number | nil;
declare function strrep(text: string, amount: number): string;

export namespace StringUtil {
    export function make_string(parts: string[], sep: string): string {
        let text = "";
        let index = 0;
        for (const item of parts) {
            if (index > 0) { text += sep; }
            text += item;
            index++;
        }
        return text;
    }

    export function split(text: string, sep: string): [string[], number] {
        const out: string[] = [];
        const size = strlen(text);
        if (sep === "") {
            for (let i = 1; i <= size; i++) {
                out.push(strsub(text, i, i));
            }
            return [out, out.length];
        }
        let start = 1;
        while (true) {
            const pos = strfind(text, sep, start, 1);
            if (pos !== nil) {
                out.push(strsub(text, start, pos - 1));
                start = pos + strlen(sep);
            } else {
                out.push(strsub(text, start, size));
                break;
            }
        }
        return [out, out.length];
    }

    export function LPad(text: string, length: number, pad: string = " "): string {
        const size = strlen(text);
        if (size >= length) { return text; }
        return strrep(pad, length - size) + text;
    }
}
