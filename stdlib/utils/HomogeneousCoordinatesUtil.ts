declare function error(message: string): void;
declare function rawset(row: number[], luaIndex: number, value: number): void;

export namespace HomogeneousCoordinatesUtil {
    function row(m: Matrix, i: number): number[] {
        const r = m[i];
        if (r !== nil) { return r; }
        error("missing transform row " + tostring(i));
        return [];
    }

    function at(v: number[], i: number): number {
        const x = v[i];
        if (x !== nil) { return x; }
        error("missing transform component " + tostring(i));
        return 0;
    }

    function xyz(v: number[]): number[] {
        return [at(v, 0), at(v, 1), at(v, 2)];
    }

    function translation(x: number, y: number, z: number): Matrix {
        return [[1,0,0,x], [0,1,0,y], [0,0,1,z], [0,0,0,1]];
    }

    export function system_matrix_to_homogeneous_coordinates(m: number[]): Matrix {
        return [
            [at(m,0), at(m,1), at(m,2), at(m,3)],
            [at(m,4), at(m,5), at(m,6), at(m,7)],
            [at(m,8), at(m,9), at(m,10), at(m,11)],
            [0,0,0,1]
        ];
    }

    export function homogeneous_coordinates_to_system_matrix(m: Matrix): number[] {
        const result: number[] = [];
        for (let i = 0; i < 3; i++) {
            const r = row(m, i);
            for (let j = 0; j < 4; j++) { result.push(at(r, j)); }
        }
        return result;
    }

    export function copy(m: Matrix): Matrix {
        const result: Matrix = [];
        for (let i = 0; i < 4; i++) {
            const r = row(m, i);
            result.push([at(r,0), at(r,1), at(r,2), at(r,3)]);
        }
        return result;
    }

    export function get_transform_matrix_by_hc(m: Matrix): Matrix {
        return [xyz(row(m,0)), xyz(row(m,1)), xyz(row(m,2))];
    }

    export function get_translation_matrix_by_vec(v: number[]): Matrix|nil {
        if (type(v) !== "table" || v.length !== 3) {
            LoggerModule.error("HomogeneousCoordinatesUtil.get_translation_matrix_by_vec", "expected 3 components");
            return nil;
        }
        return translation(at(v,0), at(v,1), at(v,2));
    }

    export function get_axis_vecs_by_hc(m: Matrix): [number[], number[], number[]] {
        return [VectorUtil.to_unit_vec(xyz(row(m,0))), VectorUtil.to_unit_vec(xyz(row(m,1))),
            VectorUtil.to_unit_vec(xyz(row(m,2)))];
    }

    export function get_direction_vec(m: Matrix): number[] {
        return VectorUtil.to_unit_vec([at(row(m,0),0), at(row(m,1),0), at(row(m,2),0)]);
    }

    export function get_position_vec_by_hc(m: Matrix): number[] {
        return [at(row(m,0),3), at(row(m,1),3), at(row(m,2),3)];
    }

    export function get_move_origin_translation_matrix_by_hc(m: Matrix): Matrix {
        return translation(-at(row(m,0),3), -at(row(m,1),3), -at(row(m,2),3));
    }

    export function get_move_back_translation_matrix_by_hc(m: Matrix): Matrix {
        return translation(at(row(m,0),3), at(row(m,1),3), at(row(m,2),3));
    }

    export function get_scale_matrix(x: number, y: number, z: number): Matrix {
        return [[x,0,0,0], [0,y,0,0], [0,0,z,0], [0,0,0,1]];
    }

    export function get_uniform_scale_matrix(s: number): Matrix {
        return HomogeneousCoordinatesUtil.get_scale_matrix(s, s, s);
    }

    export function get_scale_by_hc(m: Matrix): [number, number, number] {
        return [VectorUtil.norm(xyz(row(m,0))), VectorUtil.norm(xyz(row(m,1))), VectorUtil.norm(xyz(row(m,2)))];
    }

    export function get_rotation_matrix_by_vec(v: number[], angle: number): Matrix {
        const x = at(v,0);
        const y = at(v,1);
        const z = at(v,2);
        const c = MathUtil.cos(angle);
        const s = MathUtil.sin(angle);
        const t = 1 - c;
        return [
            [t*x*x+c, t*x*y-s*z, t*x*z+s*y, 0],
            [t*x*y+s*z, t*y*y+c, t*y*z-s*x, 0],
            [t*x*z-s*y, t*y*z+s*x, t*z*z+c, 0],
            [0,0,0,1]
        ];
    }

    export function get_mirror_matrix(x: boolean, y: boolean, z: boolean): Matrix {
        return HomogeneousCoordinatesUtil.get_scale_matrix(x ? -1 : 1, y ? -1 : 1, z ? -1 : 1);
    }

    export function set_position_vec(m: Matrix, v: number[]): Matrix {
        // Keep the original row references. Lua rawset uses one-based indices.
        for (let i = 0; i < 3; i++) { rawset(row(m,i), 4, at(v,i)); }
        return m;
    }

    export function merge(transform: Matrix, position: number[]): Matrix {
        const result = HomogeneousCoordinatesUtil.get_transform_matrix_by_hc(transform);
        for (let i = 0; i < 3; i++) {
            const r = row(result,i);
            r.push(at(position,i));
        }
        result.push([0,0,0,1]);
        return result;
    }
}
