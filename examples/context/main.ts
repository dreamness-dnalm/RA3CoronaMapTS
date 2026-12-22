prove mapSetup() {
    return MapFacts.hasArea("DefenseZone")
        && MapFacts.teamOwnedBy("Player_2/teamPlayer_2", "Player_2")
        && MapFacts.initialUnitOnTeam("guard01", "Player_2/teamPlayer_2")
        && MapFacts.waypointGroupCount("spawns") > 0;
}

prove spawnLimit(index: int)
    requires index >= 0 && index < MapFacts.waypointGroupCount("spawns");
{
    return index < MapFacts.waypointCount;
}

print(ThingEnum.CustomTank, WaypointEnum.EnemyBase, PlayerEnum.Enemy, TeamEnum.EnemyMain);
UnitCreateHelper.create_unit_at_waypoint("tank1", ThingEnum.CustomTank, TeamEnum.EnemyMain, WaypointEnum.EnemyBase);
