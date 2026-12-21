interface UnitState { __unit_auto_number: number; }
interface ArchiveGlobals {
    UnitHelper: UnitState;
    SavedGameDataTable?: string[];
    LuaLib_DisableSaveFeature?: boolean;
    LuaLib_TemporaryForbidSaveFeature?: boolean;
}

declare function globals(): ArchiveGlobals;
declare function setglobal(key: string, value: any): void;
declare function rawget(owner: any, key: any): any;
declare function call(provider: function, args: table): any;
declare function getn(list: table): number;
declare function tinsert(list: table, item: string): void;
export namespace ArchiveModule {
    export let __custom_auto_load_lua_files: string[] = [];
    export let __last_load_data_frame_num: number|nil = nil;
    export let __custom_saved_data: any = nil;
    export let __save_data_function: function|nil = nil;
    export let __save_data_callback: function|nil = nil;

    export function set_auto_load_lua_files(files: string|string[]): void {
        if (type(files) == "table") { ArchiveModule.__custom_auto_load_lua_files = files; }
        else if (type(files) == "string") { ArchiveModule.__custom_auto_load_lua_files = [files]; }
        else { LoggerModule.error("ArchiveModule", "Expected a script name or list"); }
    }
    export function set_save_data_function(provider: function|nil): void {
        ArchiveModule.__save_data_function = provider;
    }
    export function set_save_data_callback(hook: function|nil): void {
        ArchiveModule.__save_data_callback = hook;
    }
    export function fetch_and_clean_saved_data(): any {
        const data = ArchiveModule.__custom_saved_data;
        ArchiveModule.__custom_saved_data = nil;
        return data;
    }
    export function disable_save_feature(): void {
        setglobal("LuaLib_DisableSaveFeature", true);
        exDisableWBScript("lua_lib_auto_load.lua");
    }
    export function allow_save(allow: boolean): void {
        setglobal("LuaLib_TemporaryForbidSaveFeature", !allow);
    }
    export function get_last_load_data_frame_number(): number|nil {
        return ArchiveModule.__last_load_data_frame_num;
    }
    export function __load_data(): void {
        const env = globals();
        const saved = env.SavedGameDataTable;
        if (saved !== nil) {
            setglobal("SavedGameDataTable", nil);
            const meta = saved[0];
            const custom = saved[1];
            if (meta !== nil) {
                const info = SerializeUtil.deserialize(meta);
                if (type(info) == "table") {
                    const id = rawget(info, "__unit_auto_number");
                    const scripts = rawget(info, "__custom_auto_load_lua_files");
                    if (type(id) == "number") {
                        const helper = env.UnitHelper;
                        helper.__unit_auto_number = id;
                    }
                    if (type(scripts) == "table") {
                        const names: string[] = [];
                        for (let i = 1; i <= getn(scripts); i++) {
                            const name = rawget(scripts, i);
                            if (type(name) == "string") { tinsert(names, name); }
                        }
                        ArchiveModule.__custom_auto_load_lua_files = names;
                    }
                }
            }
            const files = ArchiveModule.__custom_auto_load_lua_files;
            for (let j = 0; j < files.length; j++) {
                const file = files[j];
                if (file !== nil) { exEnableWBScript(file); }
            }
            ArchiveModule.__custom_saved_data = nil;
            if (custom !== nil) { ArchiveModule.__custom_saved_data = SerializeUtil.deserialize(custom); }
        }
    }
    function onSaveGame(data: table): boolean {
        const hook = ArchiveModule.__save_data_callback;
        if (hook !== nil) { hook(); }
        const env = globals();
        if (env.LuaLib_DisableSaveFeature || env.LuaLib_TemporaryForbidSaveFeature) { return false; }
        const helper = env.UnitHelper;
        const meta: table = {
            __unit_auto_number: helper.__unit_auto_number,
            __custom_auto_load_lua_files: ArchiveModule.__custom_auto_load_lua_files
        };
        const [header, headerOk, headerError] = SerializeUtil.serialize(meta);
        const provider = ArchiveModule.__save_data_function;
        let value: any = nil;
        if (provider !== nil) { value = call(provider, {}); }
        const [payload, payloadOk, payloadError] = SerializeUtil.serialize(value);
        if (header !== nil && payload !== nil) {
            tinsert(data, header);
            tinsert(data, payload);
            return true;
        }
        LoggerModule.error("ArchiveModule.OnSaveGame", headerError + payloadError);
        return false;
    }
}
setglobal("OnSaveGame", onSaveGame);
if (GetFrame() > 1) {
    ArchiveModule.__last_load_data_frame_num = GetFrame();
    exEnableWBScript("LuaLibAutoLoadRunner.lua");
}
