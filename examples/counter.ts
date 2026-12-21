function unlocked(power: boolean, ready: boolean): boolean {
    return power && ready;
}
prove safety(a: boolean, b: boolean) {
    return !unlocked(a, b) || a;
}
const key = "counter_1";
let ticks: number = 0;
CounterModule.set_counter_value(key, ticks);
CounterModule.show_counter(key, "COUNTER:counter_1");
frame {
    ticks = ticks + 1;
    CounterModule.set_counter_value(key, ticks);
    assert(CounterModule.get_counter_value(key) === ticks);
    if (unlocked(ticks >= 3, true)) {
        print("ready", ticks);
    }
}
