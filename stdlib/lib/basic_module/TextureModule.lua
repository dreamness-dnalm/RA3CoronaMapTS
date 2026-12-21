TextureModule = {}

TextureCompressionEnum = {
    DXT1 = "DXT1",
    DXT5 = "DXT5",
    A8R8G8B8 = "A8R8G8B8"
}

--- 从base64创建纹理
--- @param base64 string base64; 支持jpg/png/dds格式, 如果为dds格式, 则后两个参数无效
--- @param compression TextureCompressionEnum | nil 压缩算法, nil则使用默认压缩算法(DXT1)
--- @param generateMips boolean 是否生成mipmap, 默认false
--- @return string 纹理id
TextureModule.create_from_base64 = function(base64, compression, generateMips)
    local compression = compression or TextureCompressionEnum.DXT1
    local _gm = 0
    if generateMips then
        _gm = 1
    end
    return exTextureCreateFromBase64(base64, compression, _gm)
end

--- 定义自定义贴图
--- @param texture_id string 纹理id
--- @param coords_x number 贴图在纹理中的x位置
--- @param coords_y number 贴图在纹理中的y位置
--- @param dimensions_x number 贴图的尺寸x
--- @param dimensions_y number 贴图的尺寸y
--- @param texture_dimensions_x number 源纹理的尺寸x
--- @param texture_dimensions_y number 源纹理的尺寸y
--- @param rotated boolean 是否旋转, 默认false
--- @return string 贴图id
TextureModule.create_packed_texture_image = function(texture_id, coords_x, coords_y, dimensions_x, dimensions_y, texture_dimensions_x, texture_dimensions_y, rotated)
    if type(texture_id) ~= "string" then
        logger.error("TextureModule.create_packed_texture_image: texture_id is not a string")
        return nil
    end
    if type(coords_x) ~= "number" then
        logger.error("TextureModule.create_packed_texture_image: coords_x is not a number")
        return nil
    end
    if type(coords_y) ~= "number" then
        logger.error("TextureModule.create_packed_texture_image: coords_y is not a number")
        return nil
    end
    if type(dimensions_x) ~= "number" then
        logger.error("TextureModule.create_packed_texture_image: dimensions_x is not a number")
        return nil
    end
    if type(dimensions_y) ~= "number" then
        logger.error("TextureModule.create_packed_texture_image: dimensions_y is not a number")
        return nil
    end
    if type(texture_dimensions_x) ~= "number" then
        logger.error("TextureModule.create_packed_texture_image: texture_dimensions_x is not a number")
        return nil
    end
    if type(texture_dimensions_y) ~= "number" then
        logger.error("TextureModule.create_packed_texture_image: texture_dimensions_y is not a number")
        return nil
    end
    -- local _rotated = 0
    -- if rotated then
    --     _rotated = 1
    -- end
    return exPackedTextureImageCreate({
        Texture = texture_id,
        CoordsX = coords_x,
        CoordsY = coords_y,
        DimensionsX = dimensions_x,
        DimensionsY = dimensions_y,
        TextureDimensionsX = texture_dimensions_x,
        TextureDimensionsY = texture_dimensions_y,
        Rotated = rotated
    })
end
