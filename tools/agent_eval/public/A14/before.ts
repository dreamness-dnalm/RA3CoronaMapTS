function purchase(player: PlayerEnum): void {
    if (GetFrame() <= 3 && (MoneyModule.get_player_money(player) ?? 0) >= 100) {
        MoneyModule.add_player_money(player, -100);
    }
}

MoneyModule.set_player_money(PlayerEnum.Player_1, 99);
MoneyModule.set_player_money(PlayerEnum.Player_2, 100);
frame {
    if (GetFrame() === 2) {
        MoneyModule.add_player_money(PlayerEnum.Player_1, 1);
    }
    if (GetFrame() === 3) {
        MoneyModule.add_player_money(PlayerEnum.Player_2, 100);
    }
    purchase(PlayerEnum.Player_1);
    purchase(PlayerEnum.Player_2);
}
