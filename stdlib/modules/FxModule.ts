export namespace FxModule {
    export function play_fx_particle_system_template(fx_particle_system_template: string, x: number, y: number, z: number): void {
        if (type(fx_particle_system_template) !== "string") {
            LoggerModule.error("FxModule.play_fx_particle_system_template", "fx_particle_system_template must be a string");
            return;
        }
        if (type(x) !== "number") {
            LoggerModule.error("FxModule.play_fx_particle_system_template", "x must be a number");
            return;
        }
        if (type(y) !== "number") {
            LoggerModule.error("FxModule.play_fx_particle_system_template", "y must be a number");
            return;
        }
        if (z == nil) {
            z = 0;
        }
        if (type(z) !== "number") {
            LoggerModule.error("FxModule.play_fx_particle_system_template", "z must be a number");
            return;
        }
        exFXShowFXTemplate(fx_particle_system_template, x, y, z);
    }

    export function play_show_fx_list(fx_show_list: string, x: number, y: number, z: number): void {
        if (type(fx_show_list) !== "string") {
            LoggerModule.error("FxModule.play_show_fx_list", "fx_show_list must be a string");
            return;
        }
        if (type(x) !== "number") {
            LoggerModule.error("FxModule.play_show_fx_list", "x must be a number");
            return;
        }
        if (type(y) !== "number") {
            LoggerModule.error("FxModule.play_show_fx_list", "y must be a number");
            return;
        }
        if (z == nil) {
            z = 0;
        }
        if (type(z) !== "number") {
            LoggerModule.error("FxModule.play_show_fx_list", "z must be a number");
            return;
        }
        exFXShowFXList(fx_show_list, x, y, z);
    }
}
