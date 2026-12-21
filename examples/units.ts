const guard: Unit | nil = UnitHelper.get_unit_from_name("guard");
const miners = FilterHelper.new_filter_builder()
    .add_include_things(ThingEnum.SovietMiner)
    .build();

if (guard !== nil && guard.is_alive()) {
    assert(guard.id === 7);
    assert(miners.is_pass(guard, nil) === true);
    assert(guard.name === "guard");
} else {
    assert(false);
}

const missing = UnitHelper.get_unit_from_name("missing");
assert(missing === nil);
