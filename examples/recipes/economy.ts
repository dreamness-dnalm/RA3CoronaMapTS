let payday = 30;
frame {
    if (GetFrame() >= payday) {
        payday = payday + 30;
        MoneyModule.add_player_money(PlayerEnum.Player_1, 100);
    }
}
