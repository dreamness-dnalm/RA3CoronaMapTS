declare function call(handler: function, args: table, mode: string): void;
declare function tremove(list: table, index: number): void;
declare function setglobal(key: string, value: function|nil): void;
declare function globals(): table;
declare function rawget(owner: table, key: string): function|nil;
interface Binding { previous: function|nil; installed: function; }

interface MouseCache { mouse_pos_table: Record<string, table>; }
declare function getglobal(key: string): MouseCache;
interface ScreenPoint { X: number; Y: number; }
interface WorldPoint { X: number; Y: number; Z: number; }
interface QueuedEvent {
    event_type: string;
    source: any;
    payload: table|nil;
    frame_number: number;
    seq?: number;
}
interface Listener { id: number; handler: function; }
interface EventQueue { pending: QueuedEvent[]; net_seq: number; }

enum EventSys_EventType {
    CHAT_MESSAGE = "CHAT_MESSAGE",
    UPGRADE_COMPLETE = "UPGRADE_COMPLETE",
    MISSION_HOTSPOT = "MISSION_HOTSPOT",
    UNIT_DIE = "UNIT_DIE",
    UNIT_CREATE = "UNIT_CREATE",
    UNIT_TOP_BUTTON_CLICK = "UNIT_TOP_BUTTON_CLICK",
    CUSTOM_BUTTON_CLICK = "CUSTOM_BUTTON_CLICK",
    TOP_BUTTON_CLICK = "TOP_BUTTON_CLICK",
    DIALOG_CHOICE_CLICK = "DIALOG_CHOICE_CLICK",
    HOT_KEY_PRESS = "HOT_KEY_PRESS",
    MOUSE_POS = "MOUSE_POS"
}

export namespace EventSys {
    export let _queue: EventQueue = {pending: [], net_seq: 1};
    export let _adapter: Record<string, Binding> = {};
    export let _subscribers: Record<string, Listener[]> = {};
    export let _next_listener_id: number = 1;
    export let _registry_sub: Record<number, string> = {};
    export let _hotspots: string[] = [];
    export let _poll_hotspots: boolean = false;

    export function watch_mission_hotspot(hotspot_id: string, enable: boolean): void {
        const ids = EventSys._hotspots;
        for (let index = 0; index < ids.length; index++) {
            if (ids[index] === hotspot_id) {
                if (!enable) { tremove(ids, index + 1); }
                return;
            }
        }
        if (enable) { ids.push(hotspot_id); }
    }

    export function make_event(event_type: string, source: any, payload: table|nil): QueuedEvent {
        return {event_type: event_type, source: source, payload: payload, frame_number: GameModule.get_frame_number()};
    }

    export function push_event(event: QueuedEvent|nil): void {
        if (event !== nil) {
            const q = EventSys._queue;
            event.seq = q.net_seq;
            q.net_seq++;
            q.pending.push(event);
        }
    }

    export function emit(event_type: string, source: any, payload: table|nil): void {
        EventSys.push_event(EventSys.make_event(event_type, source, payload));
    }

    function poll_hotspots(): void {
        const ids = EventSys._hotspots;
        let index = 0;
        while (index < ids.length) {
            const id = ids[index];
            if (id !== nil && MissionHotSpotModule.is_active(id)) {
                tremove(ids, index + 1);
                EventSys.emit(EventSys_EventType.MISSION_HOTSPOT, id, {hotspot_id: id});
            } else {
                index++;
            }
        }
    }

    export function _snapshot_list(list: Listener[]|nil): Listener[] {
        const snapshot: Listener[] = [];
        if (list !== nil) {
            for (const entry of list) { snapshot.push(entry); }
        }
        return snapshot;
    }

    function ra3ts_event_notify(key: string, event: QueuedEvent): void {
        const handlers = EventSys._snapshot_list(EventSys._subscribers[key]);
        for (const entry of handlers) {
            if (entry !== nil && entry.handler !== nil) {
                call(entry.handler, [event], "x");
            }
        }
    }

    export function _dispatch_one(event: QueuedEvent): void {
        ra3ts_event_notify(event.event_type, event);
        ra3ts_event_notify("*", event);
    }

    export function process_frame(): void {
        if (EventSys._poll_hotspots) { poll_hotspots(); }
        const q = EventSys._queue;
        const batch = q.pending;
        // Events emitted by callbacks belong to the next frame.
        q.pending = [];
        for (const event of batch) { EventSys._dispatch_one(event); }
        if (q.pending.length > 0) {
            LoggerModule.debug("EventSys.process_frame", "deferred " + tostring(q.pending.length) + " event(s) to next frame");
        }
    }

    export function subscribe(event_type: string, handler: function): number|nil {
        if (type(event_type) !== "string") {
            LoggerModule.error("EventSys.subscribe", "event_type must be a string");
            return nil;
        }
        if (type(handler) !== "function") {
            LoggerModule.error("EventSys.subscribe", "handler must be a function");
            return nil;
        }
        const id = EventSys._next_listener_id;
        EventSys._next_listener_id++;
        const bucket: Listener[] = EventSys._subscribers[event_type] ?? [];
        EventSys._subscribers[event_type] = bucket;
        bucket.push({id: id, handler: handler});
        EventSys._registry_sub[id] = event_type;
        return id;
    }

    export function unsubscribe(id: number): void {
        if (type(id) !== "number") { return; }
        const key = EventSys._registry_sub[id];
        if (key !== nil) {
            const bucket = EventSys._subscribers[key];
            if (bucket !== nil) {
                for (let i = bucket.length; i > 0; i--) {
                    const entry = bucket[i - 1];
                    if (entry !== nil && entry.id == id) { tremove(bucket, i); }
                }
            }
            EventSys._registry_sub[id] = nil;
        }
    }

    function ra3ts_on_unit_create(created_object_id: number, created_object_instance_id: number, owner_player_name: string): void {
        EventSys.emit(EventSys_EventType.UNIT_CREATE, created_object_id, {
            created_object_id: created_object_id,
            created_object_instance_id: created_object_instance_id,
            owner_player_name: owner_player_name
        });
    }

    function ra3ts_on_unit_die(dying_object_id: number, attacker_object_id: number|nil, dying_object_instance_id: number, attacker_object_instance_id: number|nil, owner_player_name: string): void {
        EventSys.emit(EventSys_EventType.UNIT_DIE, dying_object_id, {
            dying_object_id: dying_object_id,
            attacker_object_id: attacker_object_id,
            dying_object_instance_id: dying_object_instance_id,
            attacker_object_instance_id: attacker_object_instance_id,
            owner_player_name: owner_player_name
        });
    }

    function ra3ts_on_unit_top_button_click(player_name: string, unit_id: number): void {
        EventSys.emit(EventSys_EventType.UNIT_TOP_BUTTON_CLICK, unit_id, {
            player_name: player_name,
            unit_id: unit_id
        });
    }

    function ra3ts_on_top_button_click(player_name: string, button_index: number, shift_pressed: number|nil): void {
        EventSys.emit(EventSys_EventType.TOP_BUTTON_CLICK, button_index, {
            player_name: player_name,
            button_index: button_index,
            shift_pressed: shift_pressed
        });
    }

    function ra3ts_on_dialog_choice_click(player_name: string, btn_index: number, dialog_id: number): void {
        EventSys.emit(EventSys_EventType.DIALOG_CHOICE_CLICK, dialog_id, {
            player_name: player_name,
            btn_index: btn_index,
            dialog_id: dialog_id
        });
    }

    function ra3ts_on_hot_key_press(player_name: string, command_code: number, mouse_x: number, mouse_y: number, mouse_z: number): void {
        EventSys.emit(EventSys_EventType.HOT_KEY_PRESS, command_code, {
            player_name: player_name,
            command_code: command_code,
            mouse_x: mouse_x,
            mouse_y: mouse_y,
            mouse_z: mouse_z
        });
    }

    function ra3ts_on_mouse_pos(player_name: string, screen: ScreenPoint|nil, world: WorldPoint|nil): void {
        if (screen !== nil && world !== nil) {
            const mouse = getglobal("MouseModule");
            const positions = mouse.mouse_pos_table;
            positions[player_name] = {
                screen_pos_x: screen.X, screen_pos_y: screen.Y,
                world_pos_x: world.X, world_pos_y: world.Y, world_pos_z: world.Z
            };
            EventSys.emit(EventSys_EventType.MOUSE_POS, player_name, {
                player_name: player_name, screen_pos_x: screen.X, screen_pos_y: screen.Y,
                world_pos_x: world.X, world_pos_y: world.Y, world_pos_z: world.Z
            });
        } else {
            LoggerModule.error("MouseModule.__register_mouse_pos_event_callback", "missing mouse coordinates");
        }
    }

    function ra3ts_on_custom_button_click(player_name: string, btn_index: number, is_left_mouse_down: boolean): void {
        EventSys.emit(EventSys_EventType.CUSTOM_BUTTON_CLICK, btn_index, {
            player_name: player_name,
            btn_index: btn_index,
            is_left_mouse_down: is_left_mouse_down
        });
    }


    // These three native callbacks use the raw engine argument layout.
    function ra3ts_native_top(player: string, index: number, shift: number): void {
        ra3ts_on_top_button_click(player, index, shift == 1 ? 1 : nil);
    }

    function ra3ts_native_key(player: string, code: number, pos: WorldPoint): void {
        ra3ts_on_hot_key_press(player, code, pos.X, pos.Y, pos.Z);
    }

    function ra3ts_native_custom(player: string, index: number, left: number): void {
        ra3ts_on_custom_button_click(player, index, left == 1);
    }

    // Restore only callbacks that are still owned by this adapter.
    function ra3ts_event_bind(key: string, handler: function, enable: boolean): void {
        const current = rawget(globals(), key);
        const saved = EventSys._adapter[key];
        if (enable) {
            if (saved !== nil && current == saved.installed) { return; }
            EventSys._adapter[key] = {previous: current, installed: handler};
            setglobal(key, handler);
        } else if (saved !== nil) {
            if (current == saved.installed) { setglobal(key, saved.previous); }
            EventSys._adapter[key] = nil;
        }
    }

    function on_chat(player_name: string, msg: string): void {
        EventSys.emit(EventSys_EventType.CHAT_MESSAGE, player_name, {player_name: player_name, msg: msg});
    }

    function on_upgrade(player_name: string, upgrade_instance_id: number, object_id: number|nil): void {
        EventSys.emit(EventSys_EventType.UPGRADE_COMPLETE, upgrade_instance_id, {
            player_name: player_name, upgrade_instance_id: upgrade_instance_id, object_id: object_id
        });
    }

    export function take_over_engine_event(event_type: string|nil, enable: boolean): void {
        if (event_type == EventSys_EventType.CHAT_MESSAGE || event_type == nil) {
            ra3ts_event_bind("onUserShortChatMsg", on_chat, enable);
        }
        if (event_type == EventSys_EventType.UPGRADE_COMPLETE || event_type == nil) {
            ra3ts_event_bind("onPlayerUpgradeCompleteEvent", on_upgrade, enable);
        }
        if (event_type == EventSys_EventType.MISSION_HOTSPOT || event_type == nil) {
            EventSys._poll_hotspots = enable;
        }
        if (event_type == EventSys_EventType.UNIT_CREATE || event_type == nil) {
            ra3ts_event_bind("onUnitCreateEvent", ra3ts_on_unit_create, enable);
        }
        if (event_type == EventSys_EventType.UNIT_DIE || event_type == nil) {
            ra3ts_event_bind("onUnitDieEvent", ra3ts_on_unit_die, enable);
        }
        if (event_type == EventSys_EventType.UNIT_TOP_BUTTON_CLICK || event_type == nil) {
            ra3ts_event_bind("onUnitTopBtnClickEvent", ra3ts_on_unit_top_button_click, enable);
        }
        if (event_type == EventSys_EventType.TOP_BUTTON_CLICK || event_type == nil) {
            ra3ts_event_bind("onCenterTopBtnClickEvent", ra3ts_native_top, enable);
        }
        if (event_type == EventSys_EventType.DIALOG_CHOICE_CLICK || event_type == nil) {
            ra3ts_event_bind("onUserBtnChoiceDialogEvent", ra3ts_on_dialog_choice_click, enable);
            ra3ts_event_bind("onUserLongTextDialogEvent", ra3ts_on_dialog_choice_click, enable);
        }
        if (event_type == EventSys_EventType.HOT_KEY_PRESS || event_type == nil) {
            ra3ts_event_bind("onUserHotKeyEvent", ra3ts_native_key, enable);
        }
        if (event_type == EventSys_EventType.MOUSE_POS || event_type == nil) {
            ra3ts_event_bind("onUserMousePosEvent", ra3ts_on_mouse_pos, enable);
        }
        if (event_type == EventSys_EventType.CUSTOM_BUTTON_CLICK || event_type == nil) {
            ra3ts_event_bind("onCustomBtnClickEvent", ra3ts_native_custom, enable);
        }
    }
}
