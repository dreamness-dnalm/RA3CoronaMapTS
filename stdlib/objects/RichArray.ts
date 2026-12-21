declare function getn(list: table): number;
declare function rawget(list: table, key: any): any;
declare function rawset(list: table, key: any, value: any): void;
declare function tinsert(list: table, item: any, value?: any): void;
declare function tremove(list: table, index: number): void;
declare function sort(list: table, fn?: function|nil): void;
declare function call(fn: function, args: table): any;

export class RichArray {
    _table: table;
    constructor(items: table) { this._table = items; }
    index_of(value: any): number|nil {
        for (let i = 1; i <= getn(this._table); i++) {
            if (rawget(this._table, i) == value) { return i; }
        }
        return nil;
    }
    get(index: number): any { return rawget(this._table, index); }
    set(index: number, value: any): RichArray {
        rawset(this._table, index, value);
        return this;
    }
    add(value: any, index?: number): RichArray {
        if (index !== nil) { tinsert(this._table, index, value); }
        else { tinsert(this._table, value); }
        return this;
    }
    remove(index: number): RichArray { tremove(this._table, index); return this; }
    clear(): RichArray { this._table = {}; return this; }
    size(): number { return getn(this._table); }
    to_string(): string { return TableUtil.arr_to_string(this._table); }
    to_table(): table { return this._table; }
    contains(value: any): boolean { return this.index_of(value) !== nil; }
    foreach(fn: function): void { FP.foreach(this._table, fn); }
    clone(): RichArray { return TableHelper.rich_array_from_table(this._table); }
    sort(fn?: function): RichArray {
        if (fn !== nil) { sort(this._table, fn); } else { sort(this._table); }
        return this;
    }
    reverse(): RichArray {
        const result: table = {};
        for (let i = getn(this._table); i > 0; i--) { tinsert(result, rawget(this._table, i)); }
        this._table = result;
        return this;
    }
    filter(fn: function): RichArray { return new RichArray(FP.filter(this._table, fn)); }
    map(fn: function): RichArray { return new RichArray(FP.map(this._table, fn)); }
    distinct(): RichArray { return new RichArray(TableUtil.distinct(this._table)); }
    group_by(fn: function): RichArray|nil {
        const groups: table = {};
        const buckets: table = {};
        const args: table = { n: 2 };
        const size = getn(this._table);
        for (let i = 1; i <= size; i++) {
            const value = rawget(this._table, i);
            rawset(args, 1, value);
            rawset(args, 2, i);
            const key = call(fn, args);
            if (key === nil) {
                LoggerModule.error("RichArray.group_by", "group key must not be nil");
                return nil;
            }
            if (rawget(buckets, key) === nil) {
                const bucket: table = {};
                rawset(buckets, key, bucket);
                tinsert(groups, { key: key, values: new RichArray(bucket) });
            }
            const items = rawget(buckets, key);
            if (type(items) == "table") { tinsert(items, value); }
        }
        return new RichArray(groups);
    }
}
