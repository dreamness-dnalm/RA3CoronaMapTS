import { find } from "./rules";
UnitCreateHelper.create_unit_at_waypoint("guard", "AlliedAntiVehicleVehicleTech1", "Player_1/teamPlayer_1", "Player_1_Start");
assert(find("guard") !== nil && find("absent") === nil);
