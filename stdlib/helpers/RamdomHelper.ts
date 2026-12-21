declare function getn(list: table): number;
declare function floor(value: number): number;
declare function rawget(list: table, key: number): any;
declare function rawset(list: table, key: number, value: any): void;
declare function tinsert(list: table, item: any): void;
declare function tremove(list: table, index: number): void;

// Preserve the original filename and public spelling for existing maps.
export namespace RandomHelper {
    export function random_float(): number { return GetRandomNumber(); }
    export function randon_range_float(low: number, high: number): number {
        return (high - low) * RandomHelper.random_float() + low;
    }
    export function random_range_int(low: number, high: number): number {
        return floor(RandomHelper.randon_range_float(low, high));
    }
    function pick(size: number): number {
        const index = RandomHelper.random_range_int(1, size + 1);
        if (index > size) { return size; }
        return index;
    }
    export function choice(list: table): any {
        if (getn(list) == 0) { return nil; }
        return rawget(list, pick(getn(list)));
    }
    export function choices(list: table, count: number): table {
        const result: table = {};
        const pool = TableUtil.array_shallow_copy(list);
        for (let i = 1; i <= count && getn(pool) > 0; i++) {
            const index = pick(getn(pool));
            tinsert(result, rawget(pool, index));
            tremove(pool, index);
        }
        return result;
    }
    export function shuffle(list: table): table {
        const result = TableUtil.array_shallow_copy(list);
        const size = getn(list);
        for (let i = 1; i <= size; i++) {
            const j = pick(size);
            const item = rawget(result, i);
            rawset(result, i, rawget(result, j));
            rawset(result, j, item);
        }
        return result;
    }
}
