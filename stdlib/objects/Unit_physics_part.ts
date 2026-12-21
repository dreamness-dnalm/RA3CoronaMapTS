extend Unit {

    get_position(): [number|nil,number|nil,number|nil] {
        return UnitPhysicsModule.get_position(this.unit_table);
    }

    get_position_vec(): number[]|nil {
        const [x,y,z] = this.get_position();
        if (x !== nil && y !== nil && z !== nil) { return [x,y,z]; }
        return nil;
    }

    move_to(x: number, y: number, z: number): void {
        if (type(x) !== "number") {
            LoggerModule.error("Unit:move_to", "x must be a number");
            return;
        }
        if (type(y) !== "number") {
            LoggerModule.error("Unit:move_to", "y must be a number");
            return;
        }
        if (type(z) !== "number") {
            LoggerModule.error("Unit:move_to", "z must be a number");
            return;
        }
        UnitPhysicsModule.move_to(this.id, x, y, z);
    }

    set_position(x: number, y: number, z: number|nil): void {
        if (type(x) !== "number") {
            LoggerModule.error("Unit:set_position", "x must be a number");
            return;
        }
        if (type(y) !== "number") {
            LoggerModule.error("Unit:set_position", "y must be a number");
            return;
        }
        if (type(z) !== "number" && z !== nil) {
            LoggerModule.error("Unit:set_position", "z must be a number or nil");
            return;
        }
        UnitPhysicsModule.set_position(this.unit_table, x, y, z);
    }

    set_position_by_vec(vec: number[]): void {
        if (type(vec) !== "table") {
            LoggerModule.error("Unit:set_position_by_vec", "vec must be a table");
            return;
        }
        if (vec.length !== 3) {
            LoggerModule.error("Unit:set_position_by_vec", "vec must have length 3");
            return;
        }
        const x = vec[0];
        const y = vec[1];
        if (x !== nil && y !== nil) {
            UnitPhysicsModule.set_position(this.unit_table, x, y, vec[2]);
        }
    }

    get_distance_2D(other_unit: Unit): number|nil {
        return UnitPhysicsModule.get_distance_2D(this.unit_table, other_unit.unit_table);
    }

    get_distance_3D(other_unit: Unit): number|nil {
        return UnitPhysicsModule.get_distance_3D(this.unit_table, other_unit.unit_table);
    }

    set_model_radius(radius: number): void {
        UnitPhysicsModule.set_model_radius(this.id, radius);
    }

    set_speed(speed: number): void {
        if (type(speed) !== "number") {
            LoggerModule.error("Unit:set_speed", "speed must be a number");
            return;
        }
        UnitPhysicsModule.set_speed(this.id, speed);
    }

    get_speed(): number|nil {
        return UnitPhysicsModule.get_speed(this.id);
    }

    set_fixed_scale(scale: number): void {
        if (type(scale) !== "number") {
            LoggerModule.error("Unit:set_fixed_scale", "scale must be a number");
            return;
        }
        UnitPhysicsModule.set_fixed_scale(this.id, scale);
    }

    is_in_player_sight(player_name: PlayerEnum): number|boolean|nil {
        if (type(player_name) !== "string") {
            LoggerModule.error("Unit:is_in_player_sight", "player_name must be a string");
            return nil;
        }
        return UnitModule.is_in_player_sight(this.unit_table, player_name);
    }

    is_in_area(area_name: string): number|nil {
        if (type(area_name) !== "string") {
            LoggerModule.error("Unit:is_in_area", "area_name must be a string");
            return nil;
        }
        return AreaModule.is_unit_in_area(this.unit_table, area_name);
    }
}
