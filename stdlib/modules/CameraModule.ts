export namespace CameraModule {
    export function enable_camera_interpolate(is_enable: boolean): void {
        if (is_enable) {
            exEnableCameraInterpolate();
        } else {
            exDisableCameraInterpolate();
        }
    }

    export function set_player_follow(player_name: PlayerEnum, pos_x: number, pos_y: number, pos_z: number, yaw: number, pitch: number, roll: number): void {
        if (type(player_name) !== "string") {
            LoggerModule.error("CameraModule.set_player_follow", "player_name must be a string");
            return;
        }
        if (type(pos_x) !== "number") {
            LoggerModule.error("CameraModule.set_player_follow", "pos_x must be a number");
            return;
        }
        if (type(pos_y) !== "number") {
            LoggerModule.error("CameraModule.set_player_follow", "pos_y must be a number");
            return;
        }
        if (type(pos_z) !== "number") {
            LoggerModule.error("CameraModule.set_player_follow", "pos_z must be a number");
            return;
        }
        if (type(yaw) !== "number") {
            LoggerModule.error("CameraModule.set_player_follow", "yaw must be a number");
            return;
        }
        if (type(pitch) !== "number") {
            LoggerModule.error("CameraModule.set_player_follow", "pitch must be a number");
            return;
        }
        if (type(roll) !== "number") {
            LoggerModule.error("CameraModule.set_player_follow", "roll must be a number");
            return;
        }
        exSetFollowCameraParam(player_name, pos_x, pos_y, pos_z, yaw, pitch, roll);
    }

    export function set_camera_pos(player_name: PlayerEnum|nil, pos_x: number, pos_y: number, pos_z: number): void {
        if (type(pos_x) !== "number") {
            LoggerModule.error("CameraModule.set_camera_pos", "pos_x must be a number");
            return;
        }
        if (type(pos_y) !== "number") {
            LoggerModule.error("CameraModule.set_camera_pos", "pos_y must be a number");
            return;
        }
        if (type(pos_z) !== "number") {
            LoggerModule.error("CameraModule.set_camera_pos", "pos_z must be a number");
            return;
        }
        if (player_name == nil) {
            exCameraAdjustPos(pos_x, pos_y, pos_z);
        } else if (type(player_name) == "string") {
            exCameraAdjustPosForPlayer(player_name, pos_x, pos_y, pos_z);
        } else {
            LoggerModule.error("CameraModule.set_camera_pos", "player_name must be a string or nil");
        }
    }

    export function set_camera_pos_by_vec(player_name: PlayerEnum|nil, pos_vec: number[]): void {
        if (type(pos_vec) !== "table") {
            LoggerModule.error("CameraModule.set_camera_pos_by_vec", "pos must be a table");
            return;
        }
        if (pos_vec.length !== 3) {
            LoggerModule.error("CameraModule.set_camera_pos_by_vec", "pos must be a table with 3 elements");
            return;
        }
        const x = pos_vec[0];
        const y = pos_vec[1];
        const z = pos_vec[2];
        if (x !== nil && y !== nil && z !== nil) { CameraModule.set_camera_pos(player_name, x, y, z); }
    }

    export function rotate_by_euler(player_name: PlayerEnum|nil, yaw: number, pitch: number, roll: number): void {
        if (type(yaw) !== "number") {
            LoggerModule.error("CameraModule.rotate_by_euler", "yaw must be a number");
            return;
        }
        if (type(pitch) !== "number") {
            LoggerModule.error("CameraModule.rotate_by_euler", "pitch must be a number");
            return;
        }
        if (type(roll) !== "number") {
            LoggerModule.error("CameraModule.rotate_by_euler", "roll must be a number");
            return;
        }
        if (player_name == nil) {
            exCameraAdjustRotationBy(yaw);
            exCameraAdjustPitchBy(pitch);
            exCameraAdjustRollBy(roll);
        } else if (type(player_name) == "string") {
            exCameraAdjustRotationByForPlayer(player_name, yaw);
            exCameraAdjustPitchByForPlayer(player_name, pitch);
            exCameraAdjustRollByForPlayer(player_name, roll);
        } else {
            LoggerModule.error("CameraModule.rotate_by_euler", "player_name must be a string or nil");
        }
    }

    export function translate_relative(player_name: PlayerEnum|nil, x: number, y: number, z: number): void {
        if (type(x) !== "number") {
            LoggerModule.error("CameraModule.translate_relative", "x must be a number");
            return;
        }
        if (type(y) !== "number") {
            LoggerModule.error("CameraModule.translate_relative", "y must be a number");
            return;
        }
        if (type(z) !== "number") {
            LoggerModule.error("CameraModule.translate_relative", "z must be a number");
            return;
        }
        if (player_name == nil) {
            exCameraAdjustPosBy(x, y, z);
        } else if (type(player_name) == "string") {
            exCameraAdjustPosByForPlayer(player_name, x, y, z);
        } else {
            LoggerModule.error("CameraModule.translate_relative", "player_name must be a string or nil");
        }
    }

    export function set_camera_rotation(player_name: PlayerEnum|nil, yaw: number|nil, pitch?: number|nil, roll?: number|nil): void {
        if (yaw == nil && pitch == nil && roll == nil) {
            LoggerModule.error("CameraModule.set_camera_rotation", "yaw, pitch, roll must not all be nil");
            return;
        }
        if (yaw !== nil && type(yaw) !== "number") {
            LoggerModule.error("CameraModule.set_camera_rotation", "yaw must be a number or nil");
            return;
        }
        if (pitch !== nil && type(pitch) !== "number") {
            LoggerModule.error("CameraModule.set_camera_rotation", "pitch must be a number or nil");
            return;
        }
        if (roll !== nil && type(roll) !== "number") {
            LoggerModule.error("CameraModule.set_camera_rotation", "roll must be a number or nil");
            return;
        }
        if (player_name == nil) {
            if (yaw !== nil) {
                exCameraAdjustRotation(yaw);
            }
            if (pitch !== nil) {
                exCameraAdjustPitch(pitch);
            }
            if (roll !== nil) {
                exCameraAdjustRoll(roll);
            }
        } else if (type(player_name) == "string") {
            if (yaw !== nil) {
                exCameraAdjustRotationForPlayer(player_name, yaw);
            }
            if (pitch !== nil) {
                exCameraAdjustPitchForPlayer(player_name, pitch);
            }
            if (roll !== nil) {
                exCameraAdjustRollForPlayer(player_name, roll);
            }
        } else {
            LoggerModule.error("CameraModule.set_camera_rotation", "player_name must be a string or nil");
        }
    }

    export function is_camera_moving_finished(): number|nil {
        return GameModule.from_ra3_boolean(EvaluateCondition("CAMERA_MOVEMENT_FINISHED"));
    }

    export function enable_camera_letter_mode(is_enable: boolean, with_radar?: boolean): void {
        if (is_enable) {
            if (with_radar) {
                ExecuteAction("CAMERA_LETTERBOX_BEGIN_WITH_RADAR");
            } else {
                ExecuteAction("CAMERA_LETTERBOX_BEGIN");
            }
        } else {
            ExecuteAction("CAMERA_LETTERBOX_END");
        }
    }

    export function enable_camera_bloom_effect(is_enable: boolean): void {
        if (is_enable) {
            ExecuteAction("CAMERA_BLOOM_EFFECT_BEGIN");
        } else {
            ExecuteAction("CAMERA_BLOOM_EFFECT_END");
        }
    }

    export function reset_camera(waypoint_name: string, duration: number, ease_in: number, ease_out: number): void {
        if (type(waypoint_name) !== "string") {
            LoggerModule.error("CameraModule.reset_camera", "waypoint_name must be a string");
            return;
        }
        if (type(duration) !== "number") {
            LoggerModule.error("CameraModule.reset_camera", "duration must be a number");
            return;
        }
        if (type(ease_in) !== "number") {
            LoggerModule.error("CameraModule.reset_camera", "ease_in must be a number");
            return;
        }
        if (type(ease_out) !== "number") {
            LoggerModule.error("CameraModule.reset_camera", "ease_out must be a number");
            return;
        }
        ExecuteAction("RESET_CAMERA", waypoint_name, duration, ease_in, ease_out);
    }
}
