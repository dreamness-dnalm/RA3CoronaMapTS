declare function call(callback: function, args: table, mode: string): void;
declare function getn(args: table): number;
declare function tremove(args: table, index: number): void;

interface SchedulerConfig {
    callback: function;
    aready_called_times: number;
    repeat_times: number | nil;
    interval_frame_num: number;
    passed_frames: number;
    is_active: number | nil;
    arguments: table;
    argument_length: number;
}
interface DelayedCall {
    callback: function;
    delay_frame_num: number;
    passed_frames: number;
    arguments: table;
    argument_length: number;
    to_remove: boolean;
}

export namespace SchedulerModule {
    export let _schedulers: SchedulerConfig[] = [];
    export let _delay_call_schedulers: DelayedCall[] = [];

    export function call_every_x_frame(callback: function, interval: number, repeat: number | nil, args: table | nil): number | nil {
        const source = "SchedulerModule.call_every_x_frame_with_arguments";
        if (type(callback) !== "function") {
            LoggerModule.error(source, "callback must be a function");
            return nil;
        }
        if (type(interval) !== "number" || interval <= 0) {
            LoggerModule.error(source, "interval_frame_num must be a number and greater than 0");
            return nil;
        }
        if (type(repeat) !== "number" && repeat !== nil) {
            LoggerModule.error(source, "repeat_num must be a number or nil");
            return nil;
        }
        if (type(args) !== "table" && args !== nil) {
            LoggerModule.error(source, "arguments must be a table or nil");
            return nil;
        }
        const list = SchedulerModule._schedulers;
        const supplied: table = args ?? {};
        list.push({
            callback: callback,
            aready_called_times: 0,
            repeat_times: repeat,
            interval_frame_num: interval,
            passed_frames: 0,
            is_active: 1,
            arguments: supplied,
            argument_length: getn(supplied)
        });
        return list.length;
    }

    export function get_config(id: number): SchedulerConfig | nil {
        const list = SchedulerModule._schedulers;
        if (id > list.length) {
            LoggerModule.error("SchedulerModule.get_config", "id is out of range");
            return nil;
        }
        return list[id - 1];
    }

    export function pause_scheduler(id: number): void {
        const task = SchedulerModule.get_config(id);
        if (task !== nil) { task.is_active = nil; }
    }
    export function resume_scheduler(id: number): void {
        const task = SchedulerModule.get_config(id);
        if (task !== nil) { task.is_active = 1; }
    }
    export function restart_scheduler(id: number): void {
        const task = SchedulerModule.get_config(id);
        if (task !== nil) {
            task.aready_called_times = 0;
            task.passed_frames = 0;
            task.is_active = 1;
        }
    }

    export function __scheduler_runner_function(): void {
        if (GetFrame() <= 1) { return; }
        LoggerModule.trace("SchedulerModuleRunner", "SchedulerModuleRunner start");
        let id = 0;
        for (const task of SchedulerModule._schedulers) {
            id++;
            const limit = task.repeat_times;
            if (limit !== nil && task.aready_called_times >= limit) {
                task.is_active = nil;
            }
            if (task.is_active) {
                task.passed_frames++;
                if (task.passed_frames >= task.interval_frame_num) {
                    task.passed_frames = 0;
                    task.aready_called_times++;
                    call(task.callback, task.arguments, "x");
                    LoggerModule.debug("SchedulerModuleRunner", "scheduler id: " + tostring(id) + " called successfully");
                    const after = task.repeat_times;
                    if (after !== nil && task.aready_called_times >= after) {
                        task.is_active = nil;
                    }
                }
            }
        }
        LoggerModule.trace("SchedulerModuleRunner", "SchedulerModuleRunner finished");
    }

    /**
     * 注册一次性延迟回调。
     * @param callback 到期时调用的函数。
     * @param delay 等待的帧数，使用正整数。
     * @param args 参数表，无参数时传 nil。
     */
    export function delay_call(callback: function, delay: number, args: table | nil): void {
        if (type(callback) !== "function") {
            LoggerModule.error("SchedulerModule.delay_call", "callback must be a function");
            return;
        }
        if (type(delay) !== "number" || delay <= 0) {
            LoggerModule.error("SchedulerModule.delay_call", "delay must be a number and greater than 0");
            return;
        }
        if (type(args) !== "table" && args !== nil) {
            LoggerModule.error("SchedulerModule.delay_call", "arguments must be a table or nil");
            return;
        }
        const list = SchedulerModule._delay_call_schedulers;
        const supplied: table = args ?? {};
        list.push({
            callback: callback,
            delay_frame_num: delay,
            passed_frames: 0,
            arguments: supplied,
            argument_length: getn(supplied),
            to_remove: false
        });
    }

    export function __delay_call_scheduler_runner_function(): void {
        if (GetFrame() <= 1) { return; }
        LoggerModule.trace("SchedulerModuleRunner", "SchedulerModuleRunner delay call start");
        const list = SchedulerModule._delay_call_schedulers;
        let id = 0;
        for (const task of list) {
            id++;
            task.passed_frames++;
            if (task.passed_frames >= task.delay_frame_num) {
                call(task.callback, task.arguments, "x");
                LoggerModule.debug("SchedulerModuleRunner", "delay call scheduler index: " + tostring(id) + " called successfully");
                task.to_remove = true;
            }
        }
        for (let i = list.length - 1; i >= 0; i--) {
            const task = list[i];
            if (task !== nil && task.to_remove) {
                tremove(list, i + 1);
            }
        }
        LoggerModule.trace("SchedulerModuleRunner", "SchedulerModuleRunner delay call finished");
    }
    export function __runner_function(): void {
        SchedulerModule.__scheduler_runner_function();
        SchedulerModule.__delay_call_scheduler_runner_function();
    }
}
