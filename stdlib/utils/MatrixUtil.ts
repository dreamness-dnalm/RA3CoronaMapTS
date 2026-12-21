export namespace MatrixUtil {
    function width(m: Matrix): number {
        const first = m[0];
        if (first !== nil) {
            const size = first.length;
            for (const row of m) {
                if (row.length !== size) { return -1; }
            }
            return size;
        }
        return 0;
    }

    export function transpose(m: Matrix): Matrix {
        const result: Matrix = [];
        const size = width(m);
        for (let j = 0; j < size; j++) {
            const column: number[] = [];
            for (const row of m) {
                const value = row[j];
                if (value !== nil) { column.push(value); }
            }
            result.push(column);
        }
        return result;
    }

    export function __dot2(a: Matrix, b: Matrix): Matrix|nil {
        if (width(a) !== b.length || width(b) < 0) {
            LoggerModule.error("MatrixUtil.__dot2", "matrix dimensions do not match");
            return nil;
        }
        const result: Matrix = [];
        const columns = MatrixUtil.transpose(b);
        for (const row of a) {
            const output: number[] = [];
            for (const column of columns) {
                const value = VectorUtil.dot(row, column);
                if (value !== nil) { output.push(value); } else { return nil; }
            }
            result.push(output);
        }
        return result;
    }

    export function __add2(a: Matrix, b: Matrix): Matrix|nil {
        if (a.length !== b.length || width(a) < 0 || width(a) !== width(b)) {
            LoggerModule.error("MatrixUtil.__add2", "matrix dimensions do not match");
            return nil;
        }
        const result: Matrix = [];
        let i = 0;
        for (const row of a) {
            const other = b[i];
            if (other !== nil) {
                const sum = VectorUtil.add(row, other);
                if (sum !== nil) { result.push(sum); } else { return nil; }
            }
            i++;
        }
        return result;
    }

    function combine(items: Matrix[], product: boolean): Matrix|nil {
        const first = items[0];
        if (first !== nil) {
            let result: Matrix = first;
            for (let i = 1; i < items.length; i++) {
                const next = items[i];
                if (next !== nil) {
                    const value = product ? MatrixUtil.__dot2(result, next) : MatrixUtil.__add2(result, next);
                    if (value !== nil) { result = value; } else { return nil; }
                } else { return nil; }
            }
            return result;
        }
        LoggerModule.error("MatrixUtil", "at least one matrix required");
        return nil;
    }

    export function dot(...items: Matrix[]): Matrix|nil {
        return combine(items, true);
    }

    export function add(...items: Matrix[]): Matrix|nil {
        return combine(items, false);
    }

    export function dot_vector(m: Matrix, v: number[]): number[]|nil {
        if (width(m) !== v.length) {
            LoggerModule.error("MatrixUtil.dot_vector", "column count must equal vector length");
            return nil;
        }
        const result: number[] = [];
        for (const row of m) {
            const value = VectorUtil.dot(row, v);
            if (value !== nil) { result.push(value); } else { return nil; }
        }
        return result;
    }

    export function m_tostring(m: Matrix): string {
        let text = "[\n";
        for (const row of m) {
            text += "[";
            for (const value of row) { text += tostring(value) + ","; }
            text += "],\n";
        }
        return text + "\n]";
    }

    export function unit_matrix(rank: number): Matrix|nil {
        if (type(rank) !== "number" || rank <= 0) {
            LoggerModule.error("MatrixUtil.unit_matrix", "rank must be a positive number");
            return nil;
        }
        const result: Matrix = [];
        for (let i = 1; i <= rank; i++) {
            const row: number[] = [];
            for (let j = 1; j <= rank; j++) { row.push(i == j ? 1 : 0); }
            result.push(row);
        }
        return result;
    }

    export function multiply(m: Matrix, num: number): Matrix|nil {
        if (type(m) !== "table" || type(num) !== "number") {
            LoggerModule.error("MatrixUtil.multiply", "expected matrix and scalar");
            return nil;
        }
        const result: Matrix = [];
        for (const row of m) {
            const scaled: number[] = [];
            for (const x of row) { scaled.push(x * num); }
            result.push(scaled);
        }
        return result;
    }
}
