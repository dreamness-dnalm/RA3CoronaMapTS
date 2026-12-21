-- 自定义图像也是用 exCustomBtnRemove 来移除
-- 也可以使用 exCustomBtnSetVisibility 以及对应的分组操作

--- 创建自定义图像 (和按钮相比没有点击事件)
--- @param config table 配置
--- @field Index number 图像索引
--- @field TextureName string 纹理名称
--- @field X number 图像 X 坐标
--- @field Y number 图像 Y 坐标
--- @field AlignX string 图像对齐方式 X
--- @field AlignY string 图像对齐方式 Y
--- @field GroupIndex number 图像分组索引
--- @field SizeX number 图像宽度
--- @field SizeY number 图像高度
--- @return number, error 图像 ID, 错误信息
function exCreateCustomImage(config) end

--- 为指定玩家创建自定义图像
--- @param player string 玩家名称
--- @param config table 配置
--- @return number, error 图像 ID, 错误信息
function exCreateCustomImageForPlayer(player, config) end


-- TODO: package
--- 批量创建自定义图像
--- @param images table 图像配置列表
--- @return nil
function exCreateCustomImages(images) end


-- TODO: package
--- 为指定玩家批量创建自定义图像
--- @param player string 玩家名称
--- @param images table 图像配置列表
--- @return nil
function exCreateCustomImagesForPlayer(player, images) end


-- TODO: bug, postpone, test, package
--- 设置图像或按钮颜色
--- @param index number 图像索引
--- @param color number 颜色 (ARGB: 0xAARRGGBB)
function exCustomImageSetColor(index, color) end


-- TODO: bug, postpone, test, package
--- 为指定玩家设置图像或按钮颜色
--- @param player string 玩家名称
--- @param index number 图像索引
--- @param color number 颜色 (ARGB: 0xAARRGGBB)
function exCustomImageSetColorForPlayer(player, index, color) end

-- TODO: bug, test, package
--- 设置图像分组颜色
--- @param group_index number 分组索引
--- @param color number 颜色 (ARGB: 0xAARRGGBB)
function exCustomImageGroupSetColor(group_index, color) end

-- -- TODO: test, package
-- --- 为指定玩家设置图像分组颜色
-- --- @param player string 玩家名称
-- --- @param groupIndex number 分组索引
-- --- @param color number 颜色 (ARGB: 0xAARRGGBB)
-- function exCustomImageGroupSetColorForPlayer(player, groupIndex, color) end


-- TODO: postpone, test, package
--- 设置图像分组深度排序
--- @example 例如：Index=2 的按钮将会覆盖显示在 Index=1 的按钮之上
--- @param group_index number 分组索引
function exCustomBtnGroupSortDepthByIndex(group_index) end

-- TODO: postpone, test, package
--- 为指定玩家设置图像分组深度排序
--- @example (1, 2) 让分组1显示在分组2之上；同一个分组内的按钮或图片按照索引（Index）顺序排列深度
--- @param group_index1 number 分组索引1
--- @param group_index2 number 分组索引2
function exCustomBtnGroupSortDepthAboveAnotherGroup(group_index1, group_index2) end

