export namespace GameModule {
    export function get_frame_number(): number {
        return GetFrame();
    }
    export function get_string_fast_hash(content: string): number {
        return FastHash(content);
    }
    export function game_over_with_victory_screen(): void {
        ExecuteAction("VICTORY");
    }
    export function game_over_with_defeat_screen(): void {
        ExecuteAction("DEFEAT");
    }
    export function game_over_with_game_over_screen(): void {
        ExecuteAction("LOCALDEFEAT");
    }
    export function game_over_with_quick_victory_screen(): void {
        ExecuteAction("QUICKVICTORY");
    }
    export function to_ra3_boolean(value: any): boolean {
        return !!value;
    }
    // Preserve the legacy library's numeric truth convention for existing callers.
    export function from_ra3_boolean(value: any): number | nil {
        if (value) { return 1; }
        return nil;
    }
    export function enable_script(script_name: string, enable: boolean): void {
        if (enable) {
            exEnableWBScript(script_name);
        } else {
            exDisableWBScript(script_name);
        }
    }
    export function get_duration_from_last_call_nanosecond(): number {
        return HighResolutionClock();
    }
    export function get_duration_from_last_call_millisecond(): number {
        return GameModule.get_duration_from_last_call_nanosecond() / 1000000;
    }
    export function get_next_unit_id(): number {
        return GetNextObjectId();
    }
    export function set_world_builder_this_player(player_name: PlayerEnum): PlayerEnum | nil {
        if (type(player_name) !== "string") {
            LoggerModule.error("GameModule.set_world_builder_this_player", "player_name must be a string");
            return nil;
        }
        return SetWorldBuilderThisPlayer(player_name);
    }
}
