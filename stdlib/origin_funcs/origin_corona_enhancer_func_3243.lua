-- TODO: test
--- 自定义按钮 删除指定自定义按钮
--- @param index number 按钮index
function exCustomBtnRemove(index) end

-- 自定义按钮点击事件函数 新增鼠标左键是否按下的参数isLeftMouse  1表示鼠标左键按下了，0表示鼠标左键没有按下
-- function onCustomBtnClickEvent(playerName, index, leftMouseDown)
  
-- end


-- 散矿矿石相关   每个矿石的价值 = 每个矿石含有的box * 每个box的价值   目前日冕每个box的价值是20

-- TODO: test
--- 获取矿石剩余box
--- @param object_id number 物体id
--- @return number 剩余box数量
function exTiberiumCrystalGetLeftBoxes(object_id) end

-- TODO: test
--- 获取矿石最大box (源码里设定的)
--- @param object_id number 物体id
--- @return number 最大box数量
function exTiberiumCrystalGetMaxBoxes(object_id) end

-- TODO: test
--- 设置矿石剩余box   boxNum指定box数量
--- @param object_id number 物体id
--- @param boxNum number 剩余box数量
function exTiberiumCrystalSetLeftBoxes(object_id, boxNum) end