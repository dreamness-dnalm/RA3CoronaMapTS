let ready1 = 0;
let ready2 = 0;

function claim(player: PlayerEnum): void {
    MoneyModule.add_player_money(player, 250);
    TopButtonModule.set_button_enabled(1, false, player);
    DialogModule.show_choice_dialog(8, "已领取 250。结束演示？仅玩家一可确认胜利。", ["确认", "继续"], player);
}

function receive(event: MapEvent): void {
    const data = event.payload;
    if (data !== nil) {
        const player = TableUtil.get_or_default(data, "player_name", "");
        if (event.event_type === "TOP_BUTTON_CLICK" && event.source === 1) {
            if (player === "Player_1" && GetFrame() >= ready1) {
                ready1 = GetFrame() + 15;
                claim(PlayerEnum.Player_1);
            }
            if (player === "Player_2" && GetFrame() >= ready2) {
                ready2 = GetFrame() + 15;
                claim(PlayerEnum.Player_2);
            }
        }
        if (event.event_type === "DIALOG_CHOICE_CLICK" && event.source === 8 &&
            player === "Player_1" && TableUtil.get_or_default(data, "btn_index", 0) === 1) {
            GameModule.game_over_with_victory_screen();
        }
    }
}

EventSys.subscribe("TOP_BUTTON_CLICK", receive);
EventSys.subscribe("DIALOG_CHOICE_CLICK", receive);
EventSys.take_over_engine_event("TOP_BUTTON_CLICK", true);
EventSys.take_over_engine_event("DIALOG_CHOICE_CLICK", true);
TopButtonModule.set_visible(true, [PlayerEnum.Player_1, PlayerEnum.Player_2]);
TopButtonModule.add_or_update_button(1, "Portrait_SovietHarvester_big", "领取 250 资金（冷却 15 帧）", [PlayerEnum.Player_1, PlayerEnum.Player_2]);
frame {
    if (GetFrame() + 1 === ready1) {
        TopButtonModule.set_button_enabled(1, true, PlayerEnum.Player_1);
    }
    if (GetFrame() + 1 === ready2) {
        TopButtonModule.set_button_enabled(1, true, PlayerEnum.Player_2);
    }
}
