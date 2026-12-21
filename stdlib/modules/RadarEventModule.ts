enum RadarEventTypeEnum {
    INFORMATION = "Information",
    CONTRUSTION = "Construction",
    UPGRADE = "Upgrade",
    UNDER_ATTACK = "Under_Attack",
    INFILTRATION = "Infiltration",
    BANNER = "Banner"
}
export namespace RadarEventModule {
    export function create_radar_event(radar_event_type: RadarEventTypeEnum, at_unit_table_or_name: SystemUnitTable|string|nil, at_team_name: string|nil, position_vec: number[]|nil): void {
        if (type(radar_event_type) !== "string") {
            LoggerModule.error("RadarEventModule.create_radar_event", "radar_event_type must be a string");
            return;
        }
        if (type(at_unit_table_or_name) !== "table" && type(at_unit_table_or_name) !== "string" && at_unit_table_or_name !== nil) {
            LoggerModule.error("RadarEventModule.create_radar_event", "at_unit_table_or_name must be a table or string or nil");
            return;
        }
        if (type(at_team_name) !== "string" && at_team_name !== nil) {
            LoggerModule.error("RadarEventModule.create_radar_event", "at_team_name must be a string or nil");
            return;
        }
        if (type(position_vec) !== "table" && position_vec !== nil) {
            LoggerModule.error("RadarEventModule.create_radar_event", "position_vec must be a table or nil");
            return;
        }
        if (at_unit_table_or_name == nil && at_team_name == nil && position_vec == nil) {
            LoggerModule.error("RadarEventModule.create_radar_event", "at_unit_table_or_name, at_team_name and position_vec cannot be nil at the same time");
            return;
        } else if (at_unit_table_or_name !== nil && at_team_name !== nil && position_vec !== nil) {
            LoggerModule.error("RadarEventModule.create_radar_event", "at_unit_table_or_name, at_team_name and position_vec cannot be not nil at the same time");
            return;
        } else if (at_unit_table_or_name !== nil) {
            ExecuteAction("OBJECT_CREATE_RADAR_EVENT", at_unit_table_or_name, radar_event_type);
        } else if (at_team_name !== nil) {
            ExecuteAction("TEAM_CREATE_RADAR_EVENT", at_team_name, radar_event_type);
        } else if (position_vec !== nil) {
            const pos_table = {X: position_vec[0], Y: position_vec[1], Z: position_vec[2]};
            ExecuteAction("RADAR_CREATE_EVENT", pos_table, radar_event_type);
        }
    }
}
