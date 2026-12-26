let wave = 0;
function spawn(name: string): void {
    UnitCreateHelper.create_unit_at_waypoint(name, "AlliedAntiVehicleVehicleTech1", "Player_1/teamPlayer_1", "Player_1_Start");
}
export function tick(): void {
    if (GetFrame() === 2) { spawn("a"); wave = 1; }
    if (GetFrame() === 5 && wave === 2) { spawn("b"); wave = 2; }
}
