const kinds: ThingEnum[] = [ThingEnum.SovietMiner, ThingEnum.SovietMCV];
const filter = FilterHelper.new_filter_builder().add_include_things(kinds).build();
const area = FilterHelper.new_area_config(0, 0, 0, 100, AreaDistTypeEnum.CENTER_2D);
const [matches, count] = filter.filter_units(area, nil);
assert(count === 1);
if (matches !== nil) {
    assert(matches.length === count);
    const first = matches[0];
    if (first !== nil) {
        assert(first.id === 7);
    }
    assert(matches[1] === nil);
    for (const unit of matches) {
        assert(unit.is_alive());
    }
} else {
    assert(false);
}
