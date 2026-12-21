declare function setglobal(key: string, callback: function): void;
export namespace ChatMsgModule {
    export function print_on_chat(message: string): void {
        if (type(message) !== "string") {
            LoggerModule.error("MsgModule.print", "content is not a string, content=" + tostring(message));
            return;
        }
        exMessageAppendToMessageArea(message);
    }

    export function register_chat_listener(func: function): void {
        setglobal("onUserShortChatMsg", func);
    }
}
