export namespace LightModule {
    export function set_light_color(light_index: number, color: Color): void {
        if (type(light_index) !== "number") {
            LoggerModule.error("LightModule.set_light_color", "light_index must be a number");
            return;
        }
        if (type(color) !== "table") {
            LoggerModule.error("LightModule.set_light_color", "color must be a table");
            return;
        }
        if (light_index == 0) {
            exLightSetMainLightColor(color.r, color.g, color.b);
        } else if (light_index == 1) {
            exLightSetAccent1Color(color.r, color.g, color.b);
        } else if (light_index == 2) {
            exLightSetAccent2Color(color.r, color.g, color.b);
        } else {
            LoggerModule.error("LightModule.set_light_color", "light_index must be 0, 1 or 2");
            return;
        }
    }

    export function set_light_direction(light_index: number, direction: Vector): void {
        if (type(light_index) !== "number") {
            LoggerModule.error("LightModule.set_light_direction", "light_index must be a number");
            return;
        }
        if (type(direction) !== "table") {
            LoggerModule.error("LightModule.set_light_direction", "direction must be a table");
            return;
        }
        if (light_index == 0) {
            exLightSetMainLightDirection(direction.x, direction.y, direction.z);
        } else if (light_index == 1) {
            exLightSetAccent1Direction(direction.x, direction.y, direction.z);
        } else if (light_index == 2) {
            exLightSetAccent2Direction(direction.x, direction.y, direction.z);
        } else {
            LoggerModule.error("LightModule.set_light_direction", "light_index must be 0, 1 or 2");
            return;
        }
    }
}
