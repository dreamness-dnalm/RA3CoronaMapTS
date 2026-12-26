MoneyModule.set_player_money(PlayerEnum.Player_1, 500);
frame {
    if (GetFrame() === 2) {
        MoneyModule.add_player_money(PlayerEnum.Player_1, 25);
    }
}
