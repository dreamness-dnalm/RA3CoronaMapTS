export namespace UnitRallyModule {
    export function set_rally_pos(object_id: number, x: number, y: number, z: number): void {
        if (type(object_id) !== "number") {
            LoggerModule.error("UnitRallyModule.set_rally_pos", "unit_id must be a number");
            return;
        }
        exObjectSetRallyPointPos(object_id, x, y, z);
    }

    export function get_rally_pos(object_id: number): [number|nil, number|nil, number|nil] {
        if (type(object_id) !== "number") {
            LoggerModule.error("UnitRallyModule.get_rally_pos", "unit_id must be a number");
            return [nil, nil, nil];
        }
        const pos = exObjectGetRallyPointPos(object_id);
        if (pos !== nil) {
            return [pos[0], pos[1], pos[2]];
        }
        LoggerModule.error("UnitRallyModule.get_rally_pos", "unit_id must be a number");
        return [nil, nil, nil];
    }
}
