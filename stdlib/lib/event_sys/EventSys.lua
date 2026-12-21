--- 事件总线：引擎回调仅 push_event，业务在 process_frame（每帧）中处理。
--- 领域事件推荐：subscribe(引擎原始类型) 内在回调里 EventSys.emit("自定义类型", ...) ，再 subscribe 自定义类型写纯业务。
EventSys = {
    _queue = {
        pending = {},
        net_seq = 1
    },
    _adapter = {},
    _subscribers = {},
    _next_listener_id = 1,
    _registry_sub = {}
}


EventSys_EventType = {  
    ----------- 引擎原始事件 ------------
    -- UNIT
    UNIT_DIE = "UNIT_DIE",
    UNIT_CREATE = "UNIT_CREATE",
    UNIT_TOP_BUTTON_CLICK = "UNIT_TOP_BUTTON_CLICK",
    CUSTOM_BUTTON_CLICK = "CUSTOM_BUTTON_CLICK",

    -- UI
    TOP_BUTTON_CLICK = "TOP_BUTTON_CLICK",
    
    DIALOG_CHOICE_CLICK = "DIALOG_CHOICE_CLICK",


    -- KEYBOARD
    HOT_KEY_PRESS = "HOT_KEY_PRESS",
    MOUSE_POS = "MOUSE_POS",
}

--- 入队；引擎回调与业务侧 emit 共用。
--- @param event table make_event / emit 构造的事件
EventSys.push_event = function(event)
    if event == nil then
        return
    end
    local q = EventSys._queue
    event.seq = q.net_seq
    q.net_seq = q.net_seq + 1
    tinsert(q.pending, event)
end

--- 取出某类型监听列表的快照（数组 of 条目表）
EventSys._snapshot_list = function(list)
    if list == nil then
        return {}
    end
    local n = getn(list)
    local out = {}
    for i = 1, n do
        out[i] = list[i]
    end
    return out
end

--- 分发单个事件：该类型订阅者，再通配 "*" 订阅者。
--- 使用 call(fn, args, 'x') 保护调用，单个 handler 异常不影响后续分发。
EventSys._dispatch_one = function(event)
    local et = event.event_type
    local subs = EventSys._subscribers[et]
    if subs ~= nil then
        local snap = EventSys._snapshot_list(subs)
        local sn = getn(snap)
        for i = 1, sn do
            local entry = snap[i]
            if entry ~= nil and entry.handler ~= nil then
                call(entry.handler, {event}, 'x')
            end
        end
    end
    local wild = EventSys._subscribers["*"]
    if wild ~= nil then
        local snap = EventSys._snapshot_list(wild)
        local sn = getn(snap)
        for i = 1, sn do
            local entry = snap[i]
            if entry ~= nil and entry.handler ~= nil then
                call(entry.handler, {event}, 'x')
            end
        end
    end
end

--- 本帧处理队列（由 EventSysRunner 每帧调用；也可在地图 update 中手动调用）。
--- 双缓冲：swap pending 后按索引遍历，handler 中 emit 的事件进入新 pending，下一帧处理。
EventSys.process_frame = function()
    local q = EventSys._queue
    local batch = q.pending
    q.pending = {}
    local n = getn(batch)
    if n == 0 then
        return
    end
    for i = 1, n do
        EventSys._dispatch_one(batch[i])
    end
    if getn(q.pending) > 0 then
        LoggerModule.debug("EventSys.process_frame",
            "deferred " .. getn(q.pending) .. " event(s) to next frame")
    end
end

--- @param event_type string 事件类型；使用 "*" 订阅所有类型
--- @param handler function function(event)
--- @return number 订阅 id，用于 unsubscribe
EventSys.subscribe = function(event_type, handler)
    if type(event_type) ~= "string" then
        LoggerModule.error("EventSys.subscribe", "event_type must be a string")
        return nil
    end
    if type(handler) ~= "function" then
        LoggerModule.error("EventSys.subscribe", "handler must be a function")
        return nil
    end
    local id = EventSys._next_listener_id
    EventSys._next_listener_id = EventSys._next_listener_id + 1
    local bucket = EventSys._subscribers[event_type]
    if bucket == nil then
        bucket = {}
        EventSys._subscribers[event_type] = bucket
    end
    tinsert(bucket, { id = id, handler = handler })
    EventSys._registry_sub[id] = event_type
    return id
end

--- @param id number subscribe 返回值
EventSys.unsubscribe = function(id)
    if type(id) ~= "number" then
        return
    end
    local et = EventSys._registry_sub[id]
    if et == nil then
        return
    end
    local arr = EventSys._subscribers[et]
    if arr ~= nil then
        local n = getn(arr)
        for i = n, 1, -1 do
            if arr[i].id == id then
                tremove(arr, i)
            end
        end
    end
    EventSys._registry_sub[id] = nil
end

--- 发射事件
--- @param event_type string
--- @param source any
--- @param payload table|nil
EventSys.emit = function(event_type, source, payload)
    EventSys.push_event(EventSys.make_event(event_type, source, payload))
end

--- 接管引擎事件
--- @param event_type EventSys_EventType | nil 事件类型, 为nil时接管所有事件
--- @param enable boolean 是否启用
EventSys.take_over_engine_event = function(event_type, enable)
    if event_type == EventSys_EventType.UNIT_CREATE or event_type == nil then
        if enable then
            UnitModule.register_create_event_callback(
                function(created_object_id, created_object_instance_id, owner_player_name)
                    EventSys.emit(EventSys_EventType.UNIT_CREATE, created_object_id, {
                        created_object_id = created_object_id,
                        created_object_instance_id = created_object_instance_id,
                        owner_player_name = owner_player_name
                    })
                end
            )
        else
            UnitModule.register_create_event_callback(nil)
        end
    end
    if event_type == EventSys_EventType.UNIT_DIE or event_type == nil then
        if enable then
            UnitHealthModule.register_die_event_callback(
                function(dying_object_id, attacker_object_id, dying_object_instance_id, attacker_object_instance_id, owner_player_name)
                    EventSys.emit(EventSys_EventType.UNIT_DIE, dying_object_id, {
                        dying_object_id = dying_object_id,
                        attacker_object_id = attacker_object_id,
                        dying_object_instance_id = dying_object_instance_id,
                        attacker_object_instance_id = attacker_object_instance_id,
                        owner_player_name = owner_player_name
                    })
                end
            )
        else
            UnitHealthModule.register_die_event_callback(nil)
        end
    end
    if event_type == EventSys_EventType.UNIT_TOP_BUTTON_CLICK or event_type == nil then
        if enable then
            UnitTopButtonModule.register_button_click_callback(
                function(player_name, unit_id)
                    EventSys.emit(EventSys_EventType.UNIT_TOP_BUTTON_CLICK, unit_id, {
                        unit_id = unit_id,
                        player_name = player_name
                    })
                end
            )
        else
            UnitTopButtonModule.register_button_click_callback(nil)
        end
    end
    if event_type == EventSys_EventType.TOP_BUTTON_CLICK or event_type == nil then
        if enable then
            TopButtonModule.register_button_click_callback(
                function(player_name, button_index, shift_pressed)
                    EventSys.emit(EventSys_EventType.TOP_BUTTON_CLICK, button_index, {
                        button_index = button_index,
                        player_name = player_name,
                        shift_pressed = shift_pressed
                    })
                end
            )
        else
            TopButtonModule.register_button_click_callback(nil)
        end
    end
    if event_type == EventSys_EventType.DIALOG_CHOICE_CLICK or event_type == nil then
        if enable then
            DialogModule.register_dialog_click_listener(
                function(player_name, btn_index, dialog_id)
                    EventSys.emit(EventSys_EventType.DIALOG_CHOICE_CLICK, dialog_id, {
                        dialog_id = dialog_id,
                        player_name = player_name,
                        btn_index = btn_index
                    })
                end
            )
        else
            DialogModule.register_dialog_click_listener(nil)
        end
    end
    if event_type == EventSys_EventType.HOT_KEY_PRESS or event_type == nil then
        if enable then
            KeyboardModule.register_hot_key_listener(
                function(player_name, command_code, mouse_x, mouse_y, mouse_z)
                    EventSys.emit(EventSys_EventType.HOT_KEY_PRESS, command_code, {
                        player_name = player_name,
                        command_code = command_code,
                        mouse_x = mouse_x,
                        mouse_y = mouse_y,
                        mouse_z = mouse_z
                    })
                end
            )
        else
            KeyboardModule.register_hot_key_listener(nil)
        end
    end
    if event_type == EventSys_EventType.MOUSE_POS or event_type == nil then
        if enable then
            MouseModule.__register_mouse_pos_event_callback(function(player_name, screen_pos, world_pos)
                if screen_pos == nil then
                    LoggerModule.error("MouseModule.__register_mouse_pos_event_callback", "screen_pos is nil")
                    return
                end
                if world_pos == nil then
                    LoggerModule.error("MouseModule.__register_mouse_pos_event_callback", "world_pos is nil")
                    return
                end
            
                MouseModule.mouse_pos_table[player_name] = {
                    screen_pos_x = screen_pos.X,
                    screen_pos_y = screen_pos.Y,
                    world_pos_x = world_pos.X,
                    world_pos_y = world_pos.Y,
                    world_pos_z = world_pos.Z,
                }

                EventSys.emit(EventSys_EventType.MOUSE_POS, player_name, {
                    player_name = player_name,
                    screen_pos_x = screen_pos.X,
                    screen_pos_y = screen_pos.Y,
                    world_pos_x = world_pos.X,
                    world_pos_y = world_pos.Y,
                    world_pos_z = world_pos.Z,
                })
            end)
        else
            MouseModule.__register_mouse_pos_event_callback(nil)
        end
    end
    if event_type == EventSys_EventType.CUSTOM_BUTTON_CLICK or event_type == nil then
        if enable then
            CustomButtonModule.register_click_event(
                function(player_name, btn_index, is_left_mouse_down)
                    EventSys.emit(EventSys_EventType.CUSTOM_BUTTON_CLICK, btn_index, {
                        player_name = player_name,
                        btn_index = btn_index,
                        is_left_mouse_down = is_left_mouse_down
                    })
                end
            )
        else
            CustomButtonModule.register_click_event(nil)
        end
    end
end

--- 创建事件
--- @param event_type EventSys_EventType 事件类型
--- @param source any 事件源
--- @param payload table 事件负载
--- @return table 事件
EventSys.make_event = function(event_type, source, payload)
    return {
        event_type = event_type,
        source = source,
        payload = payload,
        frame_number = GameModule.get_frame_number()
    }
end