// 传完整队伍 ID，例如 Player_1/teamPlayer_1，保留自定义队伍路径。
export function reinforce(name: string, thing: string, team: TeamEnum|string, waypoint: string): Unit|nil {
    const [parts, count] = StringUtil.split(team, "/");
    if (count !== 2 || parts[0] === "" || parts[1] === "" || UnitHelper.get_unit_from_name(name) !== nil) {
        return nil;
    }
    return UnitCreateHelper.create_unit_at_waypoint(name, thing, team, waypoint);
}
