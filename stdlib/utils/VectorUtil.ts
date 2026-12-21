declare function sqrt(value: number): number;

export namespace VectorUtil {
    export function norm(vec: number[]): number {
        let sum = 0;
        for (const x of vec) { sum += x * x; }
        return sqrt(sum);
    }

    export function to_unit_vec(vec: number[]): number[] {
        const n = VectorUtil.norm(vec);
        const result: number[] = [];
        for (const x of vec) { result.push(x / n); }
        return result;
    }

    function sameSize(a: number[], b: number[], caller: string): boolean {
        if (type(a) !== "table" || type(b) !== "table") {
            LoggerModule.error(caller, "vec1 and vec2 must be table");
            return false;
        }
        if (a.length !== b.length) {
            LoggerModule.error(caller, "vec1 and vec2 must have the same length");
            return false;
        }
        return true;
    }

    export function dot(a: number[], b: number[]): number|nil {
        if (!sameSize(a, b, "VectorUtil.dot")) { return nil; }
        let sum = 0;
        let i = 0;
        for (const x of a) {
            const y = b[i];
            if (y !== nil) { sum += x * y; } else { return nil; }
            i++;
        }
        return sum;
    }

    export function angle(a: number[], b: number[]): number|nil {
        const dot = VectorUtil.dot(a, b);
        if (dot !== nil) {
            return MathUtil.acos(dot / (VectorUtil.norm(a) * VectorUtil.norm(b)));
        }
        return nil;
    }

    export function cross2(a: number[], b: number[]): number|nil {
        if (!sameSize(a, b, "VectorUtil.cross2")) { return nil; }
        if (a.length !== 2) {
            LoggerModule.error("VectorUtil.cross2", "vec1 and vec2 must have length 2");
            return nil;
        }
        const x = a[0];
        const y = a[1];
        const u = b[0];
        const v = b[1];
        if (x !== nil && y !== nil && u !== nil && v !== nil) { return x * v - y * u; }
        return nil;
    }

    export function cross3(a: number[], b: number[]): number[]|nil {
        if (!sameSize(a, b, "VectorUtil.cross3")) { return nil; }
        if (a.length !== 3) {
            LoggerModule.error("VectorUtil.cross3", "vec1 and vec2 must have length 3");
            return nil;
        }
        const x = a[0];
        const y = a[1];
        const z = a[2];
        const u = b[0];
        const v = b[1];
        const w = b[2];
        if (x !== nil && y !== nil && z !== nil && u !== nil && v !== nil && w !== nil) {
            return [y * w - z * v, z * u - x * w, x * v - y * u];
        }
        return nil;
    }

    export function multiply(vec: number[], scale: number): number[]|nil {
        if (type(vec) !== "table" || type(scale) !== "number") {
            LoggerModule.error("VectorUtil.multiply", "expected a vector and a number");
            return nil;
        }
        const result: number[] = [];
        for (const x of vec) { result.push(x * scale); }
        return result;
    }

    export function angle_v2(a: number[], b: number[]): number|nil {
        const n1 = VectorUtil.norm(a);
        const n2 = VectorUtil.norm(b);
        if (n1 == 0 || n2 == 0) { return 0; }
        const u = VectorUtil.multiply(a, 1 / n1);
        const v = VectorUtil.multiply(b, 1 / n2);
        if (u !== nil && v !== nil) {
            const dot = VectorUtil.dot(u, v);
            const cross = VectorUtil.cross2(u, v);
            if (dot !== nil && cross !== nil) {
                const clamped = dot > 1 ? 1 : (dot < -1 ? -1 : dot);
                return -MathUtil.atan2(cross, clamped);
            }
        }
        return nil;
    }

    export function add(a: number[], b: number[]): number[]|nil {
        if (!sameSize(a, b, "VectorUtil.add")) { return nil; }
        const result: number[] = [];
        let i = 0;
        for (const x of a) {
            const y = b[i];
            if (y !== nil) { result.push(x + y); } else { return nil; }
            i++;
        }
        return result;
    }

    export function subtract(a: number[], b: number[]): number[]|nil {
        if (!sameSize(a, b, "VectorUtil.subtract")) { return nil; }
        const negative = VectorUtil.multiply(b, -1);
        if (negative !== nil) { return VectorUtil.add(a, negative); }
        return nil;
    }

    export function to_string(vec: number[]): string|nil {
        if (type(vec) !== "table") {
            LoggerModule.error("VectorUtil.to_string", "vec must be table");
            return nil;
        }
        return TableUtil.arr_to_string(vec);
    }

    export function point_distance(a: number[], b: number[]): number|nil {
        const delta = VectorUtil.subtract(a, b);
        if (delta !== nil) { return VectorUtil.norm(delta); }
        return nil;
    }

    export function copy(vec: number[]): number[] {
        const result: number[] = [];
        for (const x of vec) { result.push(x); }
        return result;
    }
}
