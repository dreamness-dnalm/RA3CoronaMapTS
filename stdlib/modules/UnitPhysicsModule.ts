export namespace UnitPhysicsModule {
    export function get_position(unit_table: SystemUnitTable): [number|nil,number|nil,number|nil] {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitPhysicsModule.get_position", "unit_table must be a table");
            return [nil, nil, nil];
        }
        return ObjectGetPosition(unit_table);
    }

    export function set_position(unit_table: SystemUnitTable, x: number, y: number, z: number|nil): void {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitPhysicsModule.set_position", "unit_table must be a table");
            return;
        }
        if (type(x) !== "number" || type(y) !== "number") {
            LoggerModule.error("UnitPhysicsModule.set_position", "x, y must be a number");
            return;
        }
        if (z !== nil) {
            ObjectSetPosition(unit_table, x, y, z);
        } else {
            ObjectSetPosition(unit_table, x, y);
        }
    }

    export function move_to(object_id: number, x: number, y: number, z: number): void {
        if (type(object_id) !== "number") {
            LoggerModule.error("UnitPhysicsModule.move_to", "object_id must be a number");
            return;
        }
        if (type(x) !== "number" || (!MathUtil.is_integer(x))) {
            LoggerModule.error("UnitPhysicsModule.move_to", "x must be a number(int)");
            return;
        }
        if (type(y) !== "number" || (!MathUtil.is_integer(y))) {
            LoggerModule.error("UnitPhysicsModule.move_to", "y must be a number(int)");
            return;
        }
        if (type(z) !== "number" || (!MathUtil.is_integer(z))) {
            LoggerModule.error("UnitPhysicsModule.move_to", "z must be a number(int)");
            return;
        }
        exObjectMoveTo(object_id, x, y, z);
    }

    export function get_distance_2D(unit_table_1: SystemUnitTable, unit_table_2: SystemUnitTable): number|nil {
        if (type(unit_table_1) !== "table" || type(unit_table_2) !== "table") {
            LoggerModule.error("UnitPhysicsModule.get_distance_2D", "unit_table_1 and unit_table_2 must be a table");
            return nil;
        }
        return ObjectsDistance2D(unit_table_1, unit_table_2);
    }

    export function get_distance_3D(unit_table_1: SystemUnitTable, unit_table_2: SystemUnitTable): number|nil {
        if (type(unit_table_1) !== "table" || type(unit_table_2) !== "table") {
            LoggerModule.error("UnitPhysicsModule.get_distance_3D", "unit_table_1 and unit_table_2 must be a table");
            return nil;
        }
        return ObjectsDistance3D(unit_table_1, unit_table_2);
    }

    export function get_previous_position(unit_table: SystemUnitTable): [number,number,number] {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitPhysicsModule.get_previous_position", "unit_table must be a table");
        }
        return ObjectGetPreviousPosition(unit_table);
    }

    export function set_model_radius(object_id: number, radius: number): void {
        if (type(object_id) !== "number") {
            LoggerModule.error("UnitPhysicsModule.set_model_radius", "object_id must be a number");
            return;
        }
        if (type(radius) !== "number") {
            LoggerModule.error("UnitPhysicsModule.set_model_radius", "radius must be a number");
            return;
        }
        if (!MathUtil.is_integer(radius)) {
            LoggerModule.error("UnitPhysicsModule.set_model_radius", "radius must be an integer");
            return;
        }
        exObjectSetGeometryMajorRadius(object_id, radius);
    }

    export function set_fixed_scale(object_id: number, scale: number): void {
        if (type(object_id) !== "number") {
            LoggerModule.error("UnitPhysicsModule.set_fixed_scale", "object_id must be a number");
            return;
        }
        if (type(scale) !== "number") {
            LoggerModule.error("UnitPhysicsModule.set_fixed_scale", "scale must be a number");
            return;
        }
        exObjectSetFixedScale(object_id, scale);
    }

    export function set_speed(object_id: number, speed_value: number): void {
        if (type(object_id) !== "number") {
            LoggerModule.error("UnitPhysicsModule.set_current_locomotor_speed", "object_id must be a number");
            return;
        }
        if (type(speed_value) !== "number") {
            LoggerModule.error("UnitPhysicsModule.set_current_locomotor_speed", "speed_value must be a number");
            return;
        }
        exObjectSetCurrentLocomotorSpeed(object_id, speed_value);
    }

    export function get_speed(object_id: number): number|nil {
        if (type(object_id) !== "number") {
            LoggerModule.error("UnitPhysicsModule.get_current_locomotor_speed", "object_id must be a number");
            return nil;
        }
        return exObjectGetCurrentLocomotorSpeed(object_id);
    }

    export function get_homogeneous_coordinates(unit_table: SystemUnitTable): number[][]|nil {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitPhysicsModule.get_detail_matrix", "unit_table must be a table");
            return nil;
        }
        return HomogeneousCoordinatesUtil.system_matrix_to_homogeneous_coordinates(ObjectGetTransform(unit_table));
    }

    export function set_homogeneous_coordinates(unit_table: SystemUnitTable, hc_matrix: number[][]): void {
        if (type(unit_table) !== "table") {
            LoggerModule.error("UnitPhysicsModule.set_detail_matrix", "unit_table must be a table");
            return;
        }
        if (type(hc_matrix) !== "table") {
            LoggerModule.error("UnitPhysicsModule.set_detail_matrix", "hc_matrix must be a table");
            return;
        }
        ObjectSetTransform(unit_table, HomogeneousCoordinatesUtil.homogeneous_coordinates_to_system_matrix(hc_matrix));
    }

    function apply(unit: SystemUnitTable, result: Matrix|nil): void {
        if (result !== nil) {
            UnitPhysicsModule.set_homogeneous_coordinates(unit, result);
        }
    }

    function shift(unit: SystemUnitTable, hc: Matrix, vec: number[]): void {
        const translation = HomogeneousCoordinatesUtil.get_translation_matrix_by_vec(vec);
        if (translation !== nil) { apply(unit, MatrixUtil.dot(translation, hc)); }
    }

    export function translate(unit_table: SystemUnitTable, vec: number[]): void {
        const hc = UnitPhysicsModule.get_homogeneous_coordinates(unit_table);
        if (hc !== nil) { shift(unit_table, hc, vec); }
    }

    export function translate_relatively(unit_table: SystemUnitTable, vec: number[]): void {
        const hc = UnitPhysicsModule.get_homogeneous_coordinates(unit_table);
        if (hc !== nil) {
            const transform = HomogeneousCoordinatesUtil.get_transform_matrix_by_hc(hc);
            const delta = MatrixUtil.dot_vector(transform, vec);
            if (delta !== nil) { shift(unit_table, hc, delta); }
        }
    }

    export function rotate_by_euler(unit_table: SystemUnitTable, roll_angle: number, pitch_angle: number, yaw_angle: number): void {
        const hc = UnitPhysicsModule.get_homogeneous_coordinates(unit_table);
        if (hc !== nil) {
            const [x, y, z] = HomogeneousCoordinatesUtil.get_axis_vecs_by_hc(hc);
            apply(unit_table, MatrixUtil.dot(
                HomogeneousCoordinatesUtil.get_move_back_translation_matrix_by_hc(hc),
                HomogeneousCoordinatesUtil.get_rotation_matrix_by_vec(x, roll_angle),
                HomogeneousCoordinatesUtil.get_rotation_matrix_by_vec(y, pitch_angle),
                HomogeneousCoordinatesUtil.get_rotation_matrix_by_vec(z, yaw_angle),
                HomogeneousCoordinatesUtil.get_move_origin_translation_matrix_by_hc(hc),
                hc
            ));
        }
    }

    function aroundOrigin(unit: SystemUnitTable, hc: Matrix, transform: Matrix): void {
        apply(unit, MatrixUtil.dot(
            HomogeneousCoordinatesUtil.get_move_back_translation_matrix_by_hc(hc),
            transform,
            HomogeneousCoordinatesUtil.get_move_origin_translation_matrix_by_hc(hc),
            hc
        ));
    }

    export function set_scale(unit_table: SystemUnitTable, scale: number): void {
        if (type(scale) !== "number") {
            LoggerModule.error("UnitPhysicsModule.scale", "scale must be a number");
            return;
        }
        const hc = UnitPhysicsModule.get_homogeneous_coordinates(unit_table);
        if (hc !== nil) {
            aroundOrigin(unit_table, hc, HomogeneousCoordinatesUtil.get_uniform_scale_matrix(scale));
        }
    }

    export function get_scale(unit_table: SystemUnitTable): [number|nil, number|nil, number|nil] {
        const hc = UnitPhysicsModule.get_homogeneous_coordinates(unit_table);
        if (hc !== nil) { return HomogeneousCoordinatesUtil.get_scale_by_hc(hc); }
        return [nil, nil, nil];
    }

    export function set_mirror(unit_table: SystemUnitTable, x: boolean, y: boolean, z: boolean): void {
        const hc = UnitPhysicsModule.get_homogeneous_coordinates(unit_table);
        if (hc !== nil) {
            aroundOrigin(unit_table, hc, HomogeneousCoordinatesUtil.get_mirror_matrix(x, y, z));
        }
    }

    export function get_direction_vec(unit_table: SystemUnitTable): number[]|nil {
        const hc = UnitPhysicsModule.get_homogeneous_coordinates(unit_table);
        if (hc !== nil) { return HomogeneousCoordinatesUtil.get_direction_vec(hc); }
        return nil;
    }
}
