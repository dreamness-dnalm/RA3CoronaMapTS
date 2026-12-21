enum MissionObjectiveCategoryEnum {
    ATTACK = "Attack",
    BUILD = "Build",
    CAPTURE = "Capture",
    MOVE = "Move",
    PROTECT = "Protect"
}
enum MissionObjectStatusEnum {
    HIDDEN = "Hidden",
    ACTIVE = "Active",
    COMPLETED = "Completed",
    FAILED = "Failed"
}
export namespace MissionModule {
    export function show_mission_objective(mission_id: string, is_show: boolean): void {
        if (type(mission_id) !== "string") {
            LoggerModule.error("MissionModule.show_mission_objective", "mission_id must be a string");
            return;
        }
        if (is_show) {
            ExecuteAction("SHOW_MISSION_OBJECTIVE", mission_id);
        } else {
            ExecuteAction("HIDE_MISSION_OBJECTIVE", mission_id);
        }
    }

    export function link_mission_objective(mission_id: string, is_enable: boolean, mission_object_category: MissionObjectiveCategoryEnum|nil, link_to_unit_table_or_name: SystemUnitTable|string|nil, link_to_waypoint_name: string|nil): void {
        if (type(mission_id) !== "string") {
            LoggerModule.error("MissionModule.link_mission_objective", "mission_id must be a string");
            return;
        }
        if (type(mission_object_category) !== "string" && mission_object_category !== nil) {
            LoggerModule.error("MissionModule.link_mission_objective", "mission_object_category must be a string or nil");
            return;
        }
        if (type(link_to_unit_table_or_name) !== "table" && type(link_to_unit_table_or_name) !== "string" && link_to_unit_table_or_name !== nil) {
            LoggerModule.error("MissionModule.link_mission_objective", "link_to_unit_table_or_name must be a table or string or nil");
            return;
        }
        if (type(link_to_waypoint_name) !== "string" && link_to_waypoint_name !== nil) {
            LoggerModule.error("MissionModule.link_mission_objective", "link_to_waypoint_name must be a string or nil");
            return;
        }
        let is_enable_value = GameModule.to_ra3_boolean(is_enable);
        if (link_to_unit_table_or_name == nil && link_to_waypoint_name == nil) {
            LoggerModule.error("MissionModule.link_mission_objective", "link_to_unit_table_or_name and link_to_waypoint_name cannot be nil at the same time");
            return;
        } else if (link_to_unit_table_or_name !== nil && link_to_waypoint_name !== nil) {
            LoggerModule.error("MissionModule.link_mission_objective", "link_to_unit_table_or_name and link_to_waypoint_name cannot be not nil at the same time");
            return;
        } else if (link_to_unit_table_or_name !== nil) {
            if (mission_object_category == nil) {
                ExecuteAction("LINK_MISSION_OBJECTIVE_TO_OBJECT", mission_id, link_to_unit_table_or_name, is_enable_value);
            } else {
                ExecuteAction("LINK_MISSION_OBJECTIVE_TO_OBJECT_WITH_CATEGORY", mission_id, link_to_unit_table_or_name, is_enable_value, mission_object_category);
            }
        } else {
            if (mission_object_category == nil) {
                ExecuteAction("LINK_MISSION_OBJECTIVE_TO_WAYPOINT", mission_id, link_to_waypoint_name, is_enable_value);
            } else {
                ExecuteAction("LINK_MISSION_OBJECTIVE_TO_WAYPOINT_WITH_CATEGORY", mission_id, link_to_waypoint_name, is_enable_value, mission_object_category);
            }
        }
    }

    export function set_mission_objective_status(mission_id: string, status: MissionObjectStatusEnum): void {
        if (type(mission_id) !== "string") {
            LoggerModule.error("MissionModule.set_mission_objective_status", "mission_id must be a string");
            return;
        }
        if (type(status) !== "string") {
            LoggerModule.error("MissionModule.set_mission_objective_status", "status must be a string");
            return;
        }
        ExecuteAction("SET_MISSION_OBJECTIVE_STATUS", mission_id, status);
    }
}
