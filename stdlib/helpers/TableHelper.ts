declare function ra3ts_new_RichArray(items: table): RichArray;
export namespace TableHelper {
    export function new_rich_array(): RichArray {
        return ra3ts_new_RichArray({});
    }
    export function rich_array_from_table(items: table, noCopy?: boolean|number): RichArray {
        if (noCopy) { return ra3ts_new_RichArray(items); }
        return ra3ts_new_RichArray(TableUtil.dict_shallow_copy(items));
    }
}
