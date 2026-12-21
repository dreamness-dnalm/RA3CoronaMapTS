const values = TableHelper.new_rich_array();
values.add(3).add(1).add(3);
assert(values.distinct().size() == 2);
assert(values.index_of(3) == 1);

const machine = StateMachine.new();
function onEnter(current: string, previous: string|nil): void {
    print("enter", current, previous);
}
function onLeave(current: string, previous: string|nil): void {
    print("leave", previous, current);
}
machine.add_state("idle", onEnter, onLeave);
machine.add_state("active", onEnter, onLeave);
machine.set_state("idle");
machine.switch_state("active");
