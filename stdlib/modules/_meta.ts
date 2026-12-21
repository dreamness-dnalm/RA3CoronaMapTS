declare function newtag(): number;

export namespace _meta {
    export let tags: table = {
        filter_builder_tag: newtag(),
        filter_tag: newtag(),
        player_tag: newtag(),
        unit_tag: newtag(),
        team_tag: newtag(),
        rich_array_tag: newtag(),
        rich_dict_tag: newtag(),
        state_machine_tag: newtag()
    };
    export let cache: table = {};
}
