declare function getglobal(key: string): table;
declare function setglobal(key: string, value: any): void;

enum LoggerLevelEnum { TRACE = 1, DEBUG = 2, INFO = 3, WARN = 4, ERROR = 5 }
enum LoggerTargetEnum { DEBUG_LOG_FILE = 1, DLL_LOG_FILE = 2, PUBLIC_BOARD = 3, CHAT_MSG = 4 }

export namespace LoggerModule {
    export let LoggerLevel: LoggerLevelEnum = LoggerLevelEnum.INFO;
    export let DefaultTargets: LoggerTargetEnum[] = [LoggerTargetEnum.DEBUG_LOG_FILE];

    export function setup(level: LoggerLevelEnum, targets: LoggerTargetEnum[]): void {
        LoggerModule.LoggerLevel = level;
        LoggerModule.DefaultTargets = targets;
    }

    export function log(content: string, target: LoggerTargetEnum): void {
        if (target == LoggerTargetEnum.DEBUG_LOG_FILE) {
            ExecuteAction("DEBUG_STRING", content);
        } else if (target == LoggerTargetEnum.DLL_LOG_FILE) {
            exPrintln(tostring(GetFrame()) + " " + content);
        } else if (target == LoggerTargetEnum.PUBLIC_BOARD) {
            PublicBoardModule.show_text(content, 30, nil);
        } else if (target == LoggerTargetEnum.CHAT_MSG) {
            ChatMsgModule.print_on_chat(tostring(GetFrame()) + " " + content);
        }
    }

    export function _log(level: string, pos: string, msg: any, targets: LoggerTargetEnum[]): void {
        const priority = LoggerLevelEnum[level];
        if (priority !== nil && priority >= LoggerModule.LoggerLevel) {
            const content = "<" + level + "><pos:" + pos + ">" + tostring(msg);
            for (const target of targets) { LoggerModule.log(content, target); }
        }
    }

    export function trace(pos: string, msg: string): void {
        LoggerModule._log("TRACE", pos, msg, LoggerModule.DefaultTargets);
    }
    export function debug(pos: string, msg: string): void {
        LoggerModule._log("DEBUG", pos, msg, LoggerModule.DefaultTargets);
    }
    export function info(pos: string, msg: string): void {
        LoggerModule._log("INFO", pos, msg, LoggerModule.DefaultTargets);
    }
    export function warn(pos: string, msg: string): void {
        LoggerModule._log("WARN", pos, msg, LoggerModule.DefaultTargets);
    }
    export function error(pos: string, msg: string): void {
        LoggerModule._log("ERROR", pos, msg, LoggerModule.DefaultTargets);
    }
}
setglobal("logger", getglobal("LoggerModule"));
setglobal("_ALERT", (message: string|nil) => {
    LoggerModule.error("LUA ERROR", "Lua Alert: " + (message ?? "debug string"));
});
