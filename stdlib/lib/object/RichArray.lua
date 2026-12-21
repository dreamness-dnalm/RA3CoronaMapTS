RichArray = {
    _table = {}
}

--- 获取value在数组中的索引
--- @param value any
--- @return number|nil
function RichArray:index_of(value)
    for i = 1, getn(self._table) do
        if self._table[i] == value then
            return i
        end
    end
    return nil
end

-- 获取索引位置的值
--- @param index number
--- @return any
function RichArray:get(index)
    return self._table[index]
end


--- 设置索引位置的值
--- @param index number
--- @param value any
--- @return RichArray
function RichArray:set(index, value)
    self._table[index] = value
    return self
end

-- 添加元素到数组,并制定位置, 默认末尾
--- @param value any
--- @param index number
--- @return RichArray
function RichArray:add(value, index)
    if index then
        tinsert(self._table, index, value)
    else
        tinsert(self._table, value)
    end
    return self
end

function RichArray:remove(index)
    tremove(self._table, index)
    return self
end

function RichArray:clear()
    self._table = {}
    return self
end

function RichArray:size()
    return getn(self._table)
end

function RichArray:to_string()
    return TableUtil.arr_to_string(self._table)
end

function RichArray:to_table()
    return self._table
end

function RichArray:contains(value)
    return self:index_of(value) ~= nil
end

function RichArray:foreach(func)
    for i = 1, getn(self._table) do
        func(self._table[i])
    end
end

function RichArray:clone()
    return TableHelper.rich_array_from_table(self._table, nil)
end

function RichArray:sort(func)
    sort(self._table, func)
    return self
end

function RichArray:reverse()
    local new_table = {}
    for i = getn(self._table), 1, -1 do
        tinsert(new_table, self._table[i])
    end
    self._table = new_table
    return self
end

function RichArray:filter(func)
    local new_table = {}
    for i = 1, getn(self._table) do
        if func(self._table[i]) then
            tinsert(new_table, self._table[i])
        end
    end
    return TableHelper.rich_array_from_table(new_table, 1)
end

function RichArray:map(func)
    local new_table = {}
    for i = 1, getn(self._table) do
        tinsert(new_table, func(self._table[i]))
    end
    return TableHelper.rich_array_from_table(new_table, 1)
end

function RichArray:distinct()
    return TableHelper.rich_array_from_table(TableUtil.distinct(self._table), 1)
end

function RichArray:group_by(func)
    local grouped = {}
    local key_order = {}
    for i = 1, getn(self._table) do
        local value = self._table[i]
        local key = func(value, i)
        if key == nil then
            logger.error("RichArray.group_by", "group key must not be nil")
            return nil
        end
        if grouped[key] == nil then
            grouped[key] = TableHelper.new_rich_array()
            tinsert(key_order, key)
        end
        grouped[key]:add(value)
    end

    local groups = {}
    for i = 1, getn(key_order) do
        local key = key_order[i]
        tinsert(groups, {
            key = key,
            values = grouped[key]
        })
    end
    return TableHelper.rich_array_from_table(groups, 1)
end

