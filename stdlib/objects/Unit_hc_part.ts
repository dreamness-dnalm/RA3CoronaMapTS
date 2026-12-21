extend Unit {

    get_homogeneous_coordinates(): Matrix|nil {
        return UnitPhysicsModule.get_homogeneous_coordinates(this.unit_table);
    }

    set_homogeneous_coordinates(matrix: Matrix): void {
        if (type(matrix) !== "table") {
            LoggerModule.error("Unit:set_homogeneous_coordinates", "matrix must be a table");
            return;
        }
        UnitPhysicsModule.set_homogeneous_coordinates(this.unit_table, matrix);
    }

    translate(vec: number[]): void {
        if (type(vec) !== "table") {
            LoggerModule.error("Unit:translate", "vec must be a table");
            return;
        }
        UnitPhysicsModule.translate(this.unit_table, vec);
    }

    translate_relative(vec: number[]): void {
        if (type(vec) !== "table") {
            LoggerModule.error("Unit:translate_relative", "vec must be a table");
            return;
        }
        UnitPhysicsModule.translate_relatively(this.unit_table, vec);
    }

    rotate_by_euler(roll_angle: number, pitch_angle: number, yaw_angle: number): void {
        if (type(roll_angle) !== "number" || type(pitch_angle) !== "number" || type(yaw_angle) !== "number") {
            LoggerModule.error("Unit:rotate_by_euler", "roll_angle, pitch_angle, yaw_angle must be a number");
            return;
        }
        UnitPhysicsModule.rotate_by_euler(this.unit_table, roll_angle, pitch_angle, yaw_angle);
    }

    set_scale(scale: number): void {
        if (type(scale) !== "number") {
            LoggerModule.error("Unit:set_scale", "scale must be a number");
            return;
        }
        UnitPhysicsModule.set_scale(this.unit_table, scale);
    }

    get_scale(): [number|nil,number|nil,number|nil] {
        return UnitPhysicsModule.get_scale(this.unit_table);
    }

    set_mirror(x: boolean, y: boolean, z: boolean): void {
        UnitPhysicsModule.set_mirror(this.unit_table, x, y, z);
    }

    get_direction_vec(): number[]|nil {
        return UnitPhysicsModule.get_direction_vec(this.unit_table);
    }
}

