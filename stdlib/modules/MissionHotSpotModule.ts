export namespace MissionHotSpotModule {
    export function set_visible(hot_spot_id: string, is_visible: boolean): void {
        if (type(hot_spot_id) !== "string") {
            LoggerModule.error("MissionHotSpotModule.set_visible", "hot_spot_id must be a string");
            return;
        }
        ExecuteAction("SET_MISSION_HOT_SPOT_VISIBILITY", hot_spot_id, GameModule.to_ra3_boolean(is_visible));
    }

    export function link(hot_spot_id: string, is_enable: boolean, link_to_unit_table_or_name: SystemUnitTable|string|nil, link_to_waypoint_name: string|nil): void {
        if (type(hot_spot_id) !== "string") {
            LoggerModule.error("MissionHotSpotModule.link", "hot_spot_id must be a string");
            return;
        }
        if (type(link_to_unit_table_or_name) !== "table" && type(link_to_unit_table_or_name) !== "string" && link_to_unit_table_or_name !== nil) {
            LoggerModule.error("MissionHotSpotModule.link", "link_to_unit_table_or_name must be a table or string or nil");
            return;
        }
        if (type(link_to_waypoint_name) !== "string" && link_to_waypoint_name !== nil) {
            LoggerModule.error("MissionHotSpotModule.link", "link_to_waypoint_name must be a string or nil");
            return;
        }
        if (link_to_unit_table_or_name == nil && link_to_waypoint_name == nil) {
            LoggerModule.error("MissionHotSpotModule.link", "link_to_unit_table_or_name and link_to_waypoint_name cannot be nil at the same time");
            return;
        } else if (link_to_unit_table_or_name !== nil && link_to_waypoint_name !== nil) {
            LoggerModule.error("MissionHotSpotModule.link", "link_to_unit_table_or_name and link_to_waypoint_name cannot be not nil at the same time");
            return;
        } else if (link_to_unit_table_or_name !== nil) {
            ExecuteAction("LINK_MISSION_HOT_SPOT_TO_OBJECT", hot_spot_id, link_to_unit_table_or_name, GameModule.to_ra3_boolean(is_enable));
        } else {
            ExecuteAction("LINK_MISSION_HOT_SPOT_TO_WAYPOINT", hot_spot_id, link_to_waypoint_name, GameModule.to_ra3_boolean(is_enable));
        }
    }

    export function is_active(hot_spot_id: string): number|nil {
        return GameModule.from_ra3_boolean(EvaluateCondition("MISSION_HOT_SPOT_ACTIVE", hot_spot_id));
    }
}
