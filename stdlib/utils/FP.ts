declare function getn(list: table): number;
declare function rawget(list: table, key: any): any;
declare function rawset(list: table, key: any, value: any): void;
declare function tinsert(list: table, item: any): void;
declare function call(fn: function, args: table): any;

export namespace FP {
    function valid(list: table, fn: function): boolean {
        if (type(list) == "table" && type(fn) == "function") { return true; }
        LoggerModule.error("FP", "Expected a table and a function");
        return false;
    }
    function apply(fn: function, item: any): any {
        const args: table = { n: 1 };
        rawset(args, 1, item);
        return call(fn, args);
    }
    export function map(list: table, fn: function): table {
        const result: table = {};
        if (valid(list, fn)) {
            const size = getn(list);
            for (let i = 1; i <= size; i++) { tinsert(result, apply(fn, rawget(list, i))); }
        }
        return result;
    }
    export function foreach(list: table, fn: function): void {
        if (valid(list, fn)) {
            const size = getn(list);
            for (let i = 1; i <= size; i++) { apply(fn, rawget(list, i)); }
        }
    }
    export function filter(list: table, fn: function): table {
        const result: table = {};
        if (valid(list, fn)) {
            const size = getn(list);
            for (let i = 1; i <= size; i++) {
                const item = rawget(list, i);
                if (apply(fn, item)) { tinsert(result, item); }
            }
        }
        return result;
    }
    function fold(list: table, fn: function, initial: any, start: number, step: number): any {
        let acc: any = initial;
        const size = getn(list);
        const args: table = { n: 2 };
        let i = start;
        while (i >= 1 && i <= size) {
            rawset(args, 1, acc);
            rawset(args, 2, rawget(list, i));
            acc = call(fn, args);
            i = i + step;
        }
        return acc;
    }
    export function fold_left(list: table, fn: function, initial: any): any {
        if (!valid(list, fn)) { return initial; }
        return fold(list, fn, initial, 1, 1);
    }
    export function fold_right(list: table, fn: function, initial: any): any {
        if (!valid(list, fn)) { return initial; }
        return fold(list, fn, initial, getn(list), -1);
    }
    export function reduce(list: table, fn: function): any {
        if (!valid(list, fn) || getn(list) == 0) { return nil; }
        return fold(list, fn, rawget(list, 1), 2, 1);
    }
}
