extend Unit {

    get_attachers(): [Unit[],number] {
        const [handles, count] = UnitAttachModule.get_attachers(this.id);
        const result: Unit[] = [];
        for (let i=0; i<count; i++) {
            const other = UnitHelper.get_unit_from_table(handles[i]);
            if (other !== nil) { result.push(other); }
        }
        return [result, count];
    }

    get_attachee(): [Unit[],number] {
        const [handles, count] = UnitAttachModule.get_attachee(this.id);
        const result: Unit[] = [];
        for (let i=0; i<count; i++) {
            const other = UnitHelper.get_unit_from_table(handles[i]);
            if (other !== nil) { result.push(other); }
        }
        return [result, count];
    }

    attach_to_other_unit(be_attached_unit: Unit): void {
        UnitAttachModule.attach_to_object(this.id, be_attached_unit.id);
    }

    add_attacher(attachable_unit: Unit): void {
        UnitAttachModule.attach_to_object(attachable_unit.id, this.id);
    }

    add_attacher_by_name(attachable_thing_name: AttachableThingEnum, tmp_waypoint_name: string): Unit|nil {
        if (type(attachable_thing_name) !== "string") {
            LoggerModule.error("Unit:add_attacher_by_name", "attachable_thing_name must be a string");
            return nil;
        }
        if (type(tmp_waypoint_name) !== "string") {
            LoggerModule.error("Unit:add_attacher_by_name", "tmp_waypoint_name must be a string");
            return nil;
        }
        const team = TeamModule.from_player_name(this.get_owner_player());
        if (team !== nil) {
            const created = UnitCreateHelper.create_unit_at_waypoint(
                UnitHelper.get_unit_auto_name(), attachable_thing_name,
                team, tmp_waypoint_name,
                nil, nil, nil
            );
            if (created !== nil) { this.add_attacher(created); }
            return created;
        }
        return nil;
    }
}
