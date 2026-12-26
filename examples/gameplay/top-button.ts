const subscriptions: Record<string, number> = {};

export function unbindTopButton(player: PlayerEnum, slot: number): void {
    const key = player + "/" + tostring(slot);
    const old = subscriptions[key] ?? 0;
    if (old > 0) {
        EventSys.unsubscribe(old);
        subscriptions[key] = 0;
    }
}

export function bindTopButton(player: PlayerEnum, slot: number, texture: string, text: string, handler: (event: MapEvent) => void): void {
    if (slot < 1 || slot > 6) {
        return;
    }
    unbindTopButton(player, slot);
    const key = player + "/" + tostring(slot);
    const id = EventSys.subscribe(EventSys_EventType.TOP_BUTTON_CLICK, (event: MapEvent): void => {
        const payload = event.payload;
        if (event.source === slot && payload !== nil && TableUtil.get_or_default(payload, "player_name", "") === player) {
            handler(event);
        }
    });
    subscriptions[key] = id;
    EventSys.take_over_engine_event(EventSys_EventType.TOP_BUTTON_CLICK, true);
    TopButtonModule.add_or_update_button(slot, texture, text, player);
}
