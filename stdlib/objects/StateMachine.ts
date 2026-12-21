interface StateEntry { enter_func: function; leave_func: function; func_dict: table|nil; }
declare function error(message: string): void;
declare function rawget(list: table, key: string): any;
declare function rawset(list: table, key: string, value: any): void;
declare function call(fn: function, args: table, mode: string): any;
declare function getglobal(name: string): table;

export class StateMachine {
    state_funcs: Record<string, StateEntry>;
    state: string|nil;
    constructor() {
        this.state_funcs = {};
        this.state = nil;
    }
    add_state(name: string, enter: function, leave: function, actions?: table): void {
        if (type(name) !== "string" || type(enter) !== "function" || type(leave) !== "function") {
            error("StateMachine:add_state: expected a state name and two functions");
        }
        if (actions !== nil && type(actions) !== "table") { error("Expected a function table"); }
        const entry: StateEntry = { enter_func: enter, leave_func: leave, func_dict: actions };
        const states = this.state_funcs;
        states[name] = entry;
    }
    set_state(name: string): void {
        const states = this.state_funcs;
        if (states[name] === nil) { error("StateMachine:set_state: state not found"); }
        this.state = name;
    }
    switch_state(name: string): void {
        const states = this.state_funcs;
        const target = states[name];
        const previous = this.state;
        if (target !== nil) {
            const enter = target.enter_func;
            enter(name, previous);
            this.set_state(name);
            if (previous !== nil) {
                const old = states[previous];
                if (old !== nil) {
                    const leave = old.leave_func;
                    leave(name, previous);
                }
            }
        } else { error("StateMachine:switch_state: state not found"); }
    }
    execute(name: string, args: table): void {
        const states = this.state_funcs;
        const current = this.state;
        if (type(args) !== "table") { error("StateMachine:execute: args must be a table"); }
        if (current !== nil) {
            const entry = states[current];
            if (entry !== nil) {
                const actions = entry.func_dict;
                if (actions !== nil) {
                    const fn = rawget(actions, name);
                    if (type(fn) == "function") { call(fn, args, "x"); return; }
                }
            }
        }
        error("StateMachine:execute: state or function not found");
    }
}
rawset(getglobal("StateMachine"), "new", getglobal("ra3ts_new_StateMachine"));
