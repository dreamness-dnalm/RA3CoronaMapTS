const tank = UnitCreateHelper.create_unit_at_waypoint("Scout", "AlliedAntiVehicleVehicleTech1", "Player_1/teamPlayer_1", "Player_1_Start");
const target = UnitCreateHelper.create_unit_at_waypoint("Target", "SovietAntiVehicleVehicleTech1", "Player_2/teamPlayer_2", "Player_2_Start");
assert(tank !== nil && target !== nil);
frame {
    if (tank !== nil && target !== nil) {
        if (GetFrame() === 1) {
            const byId = UnitHelper.get_unit_from_id(target.id);
            const byTable = UnitHelper.get_unit_from_table(target.unit_table);
            const named = UnitHelper.get_unit_from_name("Target");
            assert(tank.id !== target.id && byId !== nil && byId.id === target.id);
            assert(byTable !== nil && byTable.id === target.id && named !== nil && named.id === target.id);
        }
        if (GetFrame() === 15) {
            tank.set_position(1100, 500, 0);
        }
        if (GetFrame() === 30) {
            target.set_health(60);
            assert(target.get_health() === 60);
        }
        if (GetFrame() === 45) {
            target.set_health(20);
        }
        if (GetFrame() === 60) {
            target.kill();
            assert(!target.is_alive() && tank.is_alive());
            assert(UnitHelper.get_unit_from_id(target.id) === nil);
            assert(UnitHelper.get_unit_from_table(target.unit_table) === nil);
        }
    }
}
