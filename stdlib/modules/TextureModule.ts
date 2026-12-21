enum TextureCompressionEnum {
    DXT1 = "DXT1",
    DXT5 = "DXT5",
    A8R8G8B8 = "A8R8G8B8"
}
export namespace TextureModule {
    export function create_from_base64(base64: string, compression?: TextureCompressionEnum|nil, generateMips?: boolean|nil): string {
        const mode = compression ?? TextureCompressionEnum.DXT1;
        let _gm = 0;
        if (generateMips) {
            _gm = 1;
        }
        return exTextureCreateFromBase64(base64, mode, _gm);
    }

    export function create_packed_texture_image(texture_id: string, coords_x: number, coords_y: number, dimensions_x: number, dimensions_y: number, texture_dimensions_x: number, texture_dimensions_y: number, rotated: boolean): number|nil {
        if (type(texture_id) !== "string") {
            LoggerModule.error("TextureModule.create_packed_texture_image", "texture_id is not a string");
            return nil;
        }
        if (type(coords_x) !== "number") {
            LoggerModule.error("TextureModule.create_packed_texture_image", "coords_x is not a number");
            return nil;
        }
        if (type(coords_y) !== "number") {
            LoggerModule.error("TextureModule.create_packed_texture_image", "coords_y is not a number");
            return nil;
        }
        if (type(dimensions_x) !== "number") {
            LoggerModule.error("TextureModule.create_packed_texture_image", "dimensions_x is not a number");
            return nil;
        }
        if (type(dimensions_y) !== "number") {
            LoggerModule.error("TextureModule.create_packed_texture_image", "dimensions_y is not a number");
            return nil;
        }
        if (type(texture_dimensions_x) !== "number") {
            LoggerModule.error("TextureModule.create_packed_texture_image", "texture_dimensions_x is not a number");
            return nil;
        }
        if (type(texture_dimensions_y) !== "number") {
            LoggerModule.error("TextureModule.create_packed_texture_image", "texture_dimensions_y is not a number");
            return nil;
        }
        return exPackedTextureImageCreate({
            Texture: texture_id, CoordsX: coords_x, CoordsY: coords_y,
            DimensionsX: dimensions_x, DimensionsY: dimensions_y,
            TextureDimensionsX: texture_dimensions_x, TextureDimensionsY: texture_dimensions_y,
            Rotated: rotated
        });
    }
}
