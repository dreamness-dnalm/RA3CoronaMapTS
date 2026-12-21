export namespace CounterModule {
    export function get_counter_value(counter_name: string): number {
        return exCounterGetByName(counter_name);
    }

    export function set_counter_value(counter_name: string, value: number): void {
        if (type(counter_name) !== "string") {
            LoggerModule.error("CounterModule.set_counter_value", "counter_name must be a string");
            return;
        }
        if (type(value) !== "number") {
            LoggerModule.error("CounterModule.set_counter_value", "value must be a number");
            return;
        }
        exCounterSetByName(counter_name, value);
    }

    export function show_counter(counter_name: string, map_str_key: string): void {
        if (type(counter_name) !== "string") {
            LoggerModule.error("CounterModule.show_counter", "counter_name must be a string");
            return;
        }
        if (type(map_str_key) !== "string") {
            LoggerModule.error("CounterModule.show_counter", "text must be a string");
            return;
        }
        ExecuteAction("DISPLAY_COUNTER", counter_name, map_str_key);
    }

    export function hide_counter(counter_name: string): void {
        if (type(counter_name) !== "string") {
            LoggerModule.error("CounterModule.hide_counter", "counter_name must be a string");
            return;
        }
        ExecuteAction("HIDE_COUNTER", counter_name);
    }

    export function show_timer(counter_name: string, map_str_key: string): void {
        if (type(counter_name) !== "string") {
            LoggerModule.error("CounterModule.show_timer", "counter_name must be a string");
            return;
        }
        if (type(map_str_key) !== "string") {
            LoggerModule.error("CounterModule.show_timer", "text must be a string");
            return;
        }
        ExecuteAction("DISPLAY_COUNTDOWN_TIMER", counter_name, map_str_key);
    }

    export function hide_timer(counter_name: string): void {
        if (type(counter_name) !== "string") {
            LoggerModule.error("CounterModule.hide_timer", "counter_name must be a string");
            return;
        }
        ExecuteAction("HIDE_COUNTDOWN_TIMER", counter_name);
    }

    export function enable_visible_counter_or_timer(is_enable: boolean): void {
        if (is_enable) {
            ExecuteAction("ENABLE_COUNTDOWN_TIMER_DISPLAY");
        } else {
            ExecuteAction("DISABLE_COUNTDOWN_TIMER_DISPLAY");
        }
    }
}
