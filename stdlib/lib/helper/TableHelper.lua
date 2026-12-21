TableHelper = {}



TableHelper.new_rich_array = function()
    local obj = { _table = {} }
    settag(obj, _meta.tags.rich_array_tag)
    settagmethod(_meta.tags.rich_array_tag, "index", function(t, key)
        return RichArray[key]
    end)
    return obj
end


TableHelper.rich_array_from_table = function(t, no_copy)
    if type(t) ~= "table" then
        logger.error("TableHelper.rich_array_from_table", "t must be a table")
        return nil
    end

    local obj = TableHelper.new_rich_array()
    if no_copy then
        obj._table = t
    else
        for k, v in t do
            obj._table[k] = v
        end
    end
    return obj
end
