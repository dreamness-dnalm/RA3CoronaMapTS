export namespace WaypointModule {
    export function set_position(waypoint_name: string, x: number, y: number, z: number): void {
        if (type(waypoint_name) !== "string") {
            LoggerModule.error("WaypointModule.set_position", "waypoint_name must be a string");
            return;
        }
        if (type(x) !== "number" || !MathUtil.is_integer(x)) {
            LoggerModule.error("WaypointModule.set_position", "x must be a number(int)");
            return;
        }
        if (type(y) !== "number" || !MathUtil.is_integer(y)) {
            LoggerModule.error("WaypointModule.set_position", "y must be a number(int)");
            return;
        }
        if (type(z) !== "number" || !MathUtil.is_integer(z)) {
            LoggerModule.error("WaypointModule.set_position", "z must be a number(int)");
            return;
        }
        exWaypointSetPos(waypoint_name, x, y, z);
    }

    export function get_position(waypoint_name: string): [number|nil, number|nil, number|nil] {
        if (type(waypoint_name) !== "string") {
            LoggerModule.error("WaypointModule.get_position", "waypoint_name must be a string");
            return [nil, nil, nil];
        }
        const pos = exWaypointGetPos(waypoint_name);
        if (pos !== nil) {
            const x = pos[0];
            const y = pos[1];
            const z = pos[2];
            if (x !== -1 || y !== -1 || z !== -1) {
                return [x, y, z];
            }
        }
        LoggerModule.error("WaypointModule.get_position", "error waypoint_name: " + waypoint_name);
        return [nil, nil, nil];
    }
}
