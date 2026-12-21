interface ChatCache { cmd_cache: string; }
declare function strlen(text: string): number;
declare function strsub(text: string, start: number, end: number): string;
declare function dostring(command: string): any;

// Explicit opt-in for trusted offline debugging only.
export namespace ChatLuaHelper {
    export let _mate: ChatCache = { cmd_cache: "" };
    export function setup(): void {
        ChatMsgModule.register_chat_listener((player: string, message: string) => {
            const cache = ChatLuaHelper._mate;
            const command = cache.cmd_cache + message;
            const size = strlen(command);
            if (size > 1 && strsub(command, size, size) == "\\") {
                cache.cmd_cache = strsub(command, 1, size - 1);
                return;
            }
            if (size > 0) {
                cache.cmd_cache = "";
                LoggerModule.info("ChatLuaHelper", "executing command from " + player);
                ChatMsgModule.print_on_chat("cmd: " + command);
                const result = dostring(command);
                ChatMsgModule.print_on_chat(tostring(result));
            }
        });
    }
}
