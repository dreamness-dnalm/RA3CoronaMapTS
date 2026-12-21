extend Unit {

    attack_unit(target_unit: Unit, is_force_attack: boolean): void {
        UnitAttackModule.attack_unit(this.unit_table, target_unit.unit_table, is_force_attack);
    }

    attack_waypoint(waypoint_name: string): void {
        UnitAttackModule.attack_waypoint(this.unit_table, waypoint_name);
    }

    hunt(): void {
        UnitAttackModule.hunt(this.unit_table);
    }

    move_attack_to_waypoint(waypoint_name: string): void {
        UnitAttackModule.move_attack_to_waypoint(this.unit_table, waypoint_name);
    }

    move_attack_to_nearest_thing(nearby_thing: ThingEnum): void {
        UnitAttackModule.move_attack_to_nearest_thing(this.unit_table, nearby_thing);
    }

    get_target_unit(): Unit|nil {
        let target_unit_table = UnitAttackModule.get_target_unit(this.unit_table);
        if (target_unit_table == nil) {
            return nil;
        }
        return UnitHelper.get_unit_from_table(target_unit_table);
    }

    move_to_waypoint(waypoint_name: WaypointEnum): void {
        UnitAttackModule.move_to_waypoint(this.unit_table, waypoint_name);
    }

    detonate_projectile(target_unit: Unit|nil): void {
        const target = target_unit !== nil ? target_unit.unit_table : nil;
        UnitAttackModule.detonate_projectile(this.unit_table, target);
    }

    set_stance(stance_name: StanceEnum|string|number): void {
        UnitAttackModule.set_stance(this.unit_table, stance_name);
    }
}
