-- TODO: test, package
-- 取消注册单位死亡事件
function exObjectUnRegisterDieEvent() end

-- TODO: test, package
-- 取消注册单位创造事件
function exObjectUnRegisterCreateEvent() end

-- TODO: test, package
--玩家特化版的 移除某个自定义按钮
function exCustomBtnRemoveForPlayer() end

-- TODO: test, package
-- 获取单位的清雾距离
--- @param object_id number 物体id
--- @return number 清雾距离
function exObjectGetShroudClearingDistance(object_id) end

-- TODO: test, package
-- 自定义buff
--- @param stacking_limit number 最大层数
--- @param attribute_modifier_table table 属性修改表
--- @return number 属性修改id
function exAttributeModifierCreate(stacking_limit, attribute_modifier_table) end

-- TODO: test
--- 从base64创建纹理
--- @param base64 string base64
--- @param compression string | nil 压缩算法: DXT1(默认), DXT5(适中,支持半透明), A8R8G8B8(质量最好,内存占用最高)
--- @param generateMips number | nil 生成mipmap 0(默认), 1
--- @return string 纹理id
function exTextureCreateFromBase64(base64, compression, generateMips) end


-- TODO: test
--- 定义自定义贴图
--- @param packed_texture_image_table table 
--- @example {
--- Texture = 纹理id,
--- CoordsX = 贴图在纹理中的x位置,
--- CoordsY = 贴图在纹理中的y位置,
--- DimensionsX = 贴图的尺寸x,
--- DimensionsY = 贴图的尺寸y,
--- TextureDimensionsX = 源纹理的尺寸x,
--- TextureDimensionsY = 源纹理的尺寸y,
--- Rotated = 旋转
--- }
--- @return number 贴图id
function exPackedTextureImageCreate(packed_texture_image_table) end

