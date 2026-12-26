#[test]
fn generated_unit_native_arguments() {
    let scripts = corona::library().unwrap();
    let lua = |path: &str| {
        let (_, _, bytes) = scripts.iter().find(|(_, p, _)| *p == path).unwrap();
        String::from_utf8_lossy(bytes)
    };
    let unit = lua("lib/object/Unit.lua");
    assert!(unit.contains("UnitHealthModule.get_max_health(self.id)"));
    assert!(unit.contains("UnitModule.get_instance_id(self.id)"));
    let health = lua("lib/basic_module/UnitHealthModule.lua");
    assert!(health.contains("ObjectGetCurrentHealth(p_unit_table)"));
    assert!(health.contains("exObjectGetMaxHealth(p_object_id)"));
    assert!(health.contains("ObjectGetId(p_unit_table)"));
    assert!(health.contains("exObjectSetHealth(v1_object_id, p_health)"));
    let module = lua("lib/basic_module/UnitModule.lua");
    assert!(module.contains("ObjectGetInstanceId(p_object_id)"));
    assert!(module.contains(r#"ExecuteAction("SET_UNIT_REFERENCE", p_name, p_unit_table)"#));
    let events = lua("lib/event_sys/EventSys.lua");
    assert!(events.contains("ra3ts_on_unit_create(p_created_object_id, p_created_object_instance_id, p_owner_player_name)"));
    assert!(events.contains("ra3ts_on_unit_die(p_dying_object_id, p_attacker_object_id, p_dying_object_instance_id, p_attacker_object_instance_id, p_owner_player_name)"));
}
