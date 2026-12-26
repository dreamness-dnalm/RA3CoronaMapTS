import { visit } from "./rules";
const guard = UnitCreateHelper.create_unit_at_waypoint("guard", "AlliedAntiVehicleVehicleTech1", "Player_1/teamPlayer_1", "Player_1_Start");
frame {
    if (guard !== nil) {
        guard.set_position(GetFrame() * 5, 35, 0);
        const [x, y, z] = guard.get_position();
        if (x !== nil && y !== nil) { visit(x, y); }
    }
}
