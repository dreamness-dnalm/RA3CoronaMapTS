import { delayed } from "./rules";
const guard = UnitCreateHelper.create_unit_at_waypoint("guard", "AlliedAntiVehicleVehicleTech1", "Player_1/teamPlayer_1", "Player_1_Start");
frame {
    if (guard !== nil) {
        if (GetFrame() === 2) { guard.kill(); }
        if (GetFrame() === 4) { delayed(guard); }
    }
}
