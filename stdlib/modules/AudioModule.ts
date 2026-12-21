export namespace AudioModule {
    export function set_sound_volume(sound_name: SoundEnum|nil, volume: number|nil): void {
        if (type(sound_name) !== "string" && sound_name !== nil) {
            LoggerModule.error("AudioModule.set_sound_volume", "sound_name must be a string or nil");
            return;
        }
        if (type(volume) !== "number" && volume !== nil) {
            LoggerModule.error("AudioModule.set_sound_volume", "volume must be a number or nil");
            return;
        }
        if (type(volume) == "number") {
            if (volume < 0 || volume > 100) {
                LoggerModule.error("AudioModule.set_sound_volume", "volume must be between 0 and 100");
                return;
            }
            if (sound_name == nil) {
                ExecuteAction("SOUND_SET_VOLUME", volume);
            } else {
                ExecuteAction("AUDIO_OVERRIDE_VOLUME_TYPE", sound_name, volume);
            }
        } else {
            if (sound_name == nil) {
                ExecuteAction("AUDIO_RESTORE_VOLUME_ALL_TYPE", volume);
            } else {
                ExecuteAction("AUDIO_RESTORE_VOLUME_TYPE", sound_name, volume);
            }
        }
    }

    export function enable_sound(sound_name: SoundEnum|nil, is_enable: boolean): void {
        if (type(sound_name) !== "string" && sound_name !== nil) {
            LoggerModule.error("AudioModule.enable_sound", "sound_name must be a string or nil");
            return;
        }
        if (sound_name == nil) {
            if (is_enable) {
                ExecuteAction("SOUND_ENABLE_ALL");
            } else {
                LoggerModule.error("AudioModule.enable_sound", "sound_name cannot be nil when is_enable is nil");
                return;
            }
        } else {
            if (is_enable) {
                ExecuteAction("SOUND_ENABLE_TYPE", sound_name);
            } else {
                ExecuteAction("SOUND_DISABLE_TYPE", sound_name);
            }
        }
    }

    export function play_sound(sound_name: SoundEnum, from_unit_table_or_name?: SystemUnitTable|string|nil, from_waypoint_name?: string|nil, from_team_name?: string|nil): void {
        if (type(sound_name) !== "string") {
            LoggerModule.error("AudioModule.play_sound", "sound_name must be a string");
            return;
        }
        if (type(from_unit_table_or_name) !== "table" && type(from_unit_table_or_name) !== "string" && from_unit_table_or_name !== nil) {
            LoggerModule.error("AudioModule.play_sound", "from_unit_table_or_name must be a table or string or nil");
            return;
        }
        if (type(from_waypoint_name) !== "string" && from_waypoint_name !== nil) {
            LoggerModule.error("AudioModule.play_sound", "from_waypoint_name must be a string or nil");
            return;
        }
        if (type(from_team_name) !== "string" && from_team_name !== nil) {
            LoggerModule.error("AudioModule.play_sound", "from_team_name must be a string or nil");
            return;
        }
        if (from_unit_table_or_name == nil && from_waypoint_name == nil && from_team_name == nil) {
            ExecuteAction("PLAY_SOUND_EFFECT", sound_name);
        } else if (from_unit_table_or_name !== nil && from_waypoint_name == nil && from_team_name == nil) {
            ExecuteAction("SOUND_PLAY_NAMED", sound_name, from_unit_table_or_name);
        } else if (from_unit_table_or_name == nil && from_waypoint_name !== nil && from_team_name == nil) {
            ExecuteAction("PLAY_SOUND_EFFECT_AT", sound_name, from_waypoint_name);
        } else if (from_unit_table_or_name == nil && from_waypoint_name == nil && from_team_name !== nil) {
            ExecuteAction("PLAY_SOUND_EFFECT_AT_TEAM", sound_name, from_team_name);
        } else {
            LoggerModule.error("AudioModule.play_sound", "only one of from_unit_table_or_name, from_waypoint_name, from_team_name can be not nil");
            return;
        }
    }

    export function enable_eva(is_enable: boolean): void {
        ExecuteAction("EVA_SET_ENABLED_DISABLED", GameModule.to_ra3_boolean(is_enable));
    }

    export function play_eva_sound(sound_name: EvaSoundEnum, is_from_ai_commander: boolean, map_str_key?: string|nil, duration?: number|nil): void {
        if (type(sound_name) !== "string") {
            LoggerModule.error("AudioModule.play_eva_sound", "sound_name must be a string");
            return;
        }
        if (type(map_str_key) !== "string" && map_str_key !== nil) {
            LoggerModule.error("AudioModule.play_eva_sound", "map_str_key must be a string or nil");
            return;
        }
        if (type(duration) !== "number" && duration !== nil) {
            LoggerModule.error("AudioModule.play_eva_sound", "duration must be a number or nil");
            return;
        }
        if (is_from_ai_commander) {
            if (map_str_key == nil && duration == nil) {
                ExecuteAction("PLAY_SOUND_AS_AI_COCOMMANDER_DIALOG", sound_name);
            } else if (map_str_key !== nil && duration !== nil) {
                ExecuteAction("PLAY_SOUND_AS_AI_COCOMMANDER_DIALOG_WITH_SUBTITLE", sound_name, map_str_key, duration);
            } else {
                LoggerModule.error("AudioModule.play_eva_sound", "map_str_key and duration must be both nil or both not nil");
                return;
            }
        } else {
            if (map_str_key == nil && duration == nil) {
                ExecuteAction("PLAY_SOUND_AS_IF_IT_WAS_AN_EVA_EVENT", sound_name);
            } else if (map_str_key !== nil && duration !== nil) {
                ExecuteAction("PLAY_SOUND_AS_IF_IT_WAS_AN_EVA_EVENT_WITH_SUBTITLE", sound_name, map_str_key, duration);
            } else {
                LoggerModule.error("AudioModule.play_eva_sound", "map_str_key and duration must be both nil or both not nil");
                return;
            }
        }
    }

    export function play_music(music_name: MusicEnum): void {
        ExecuteAction("PATH_MUSIC_PLAY_EVENT", music_name);
    }

    export function stop_music(): void {
        ExecuteAction("PATH_MUSIC_STOP_MUSIC");
    }

    export function resume_dynamic_music(): void {
        ExecuteAction("PATH_MUSIC_ENABLE_RESUME_SYSTEM");
    }
}
