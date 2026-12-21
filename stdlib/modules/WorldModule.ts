export namespace WorldModule {
    export function get_terrain_height(x: number, y: number): number | nil {
        if (type(x) !== "number" || type(y) !== "number") {
            LoggerModule.error("WorldModule.get_terrain_height", "x and y must be a number");
            return nil;
        }
        return exTerrainGetHeightByPos(x, y);
    }
    export function get_terrain_texture_name(x: number, y: number): string | nil {
        if (type(x) !== "number" || type(y) !== "number") {
            LoggerModule.error("WorldModule.get_terrain_texture_name", "x and y must be a number");
            return nil;
        }
        return exTerrainGetTextureNameByPos(x, y);
    }
}
