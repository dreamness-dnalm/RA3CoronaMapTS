export namespace FreezeTimeModule {
    export function enable_freeze_time(is_enable: boolean, only_for_camera_moving: boolean): void {
        if (is_enable) {
            if (only_for_camera_moving) {
                ExecuteAction("CAMERA_MOD_FREEZE_TIME");
            } else {
                ExecuteAction("FREEZE_TIME");
            }
        } else {
            ExecuteAction("UNFREEZE_TIME");
        }
    }
}
