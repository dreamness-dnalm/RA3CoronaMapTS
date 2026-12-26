MoneyModule.set_player_money("Player_1", 99);
MoneyModule.set_player_money("Player_2", 100);
let tick = 0;
frame {
    tick += 1;
    if (tick === 2) { MoneyModule.add_player_money("Player_1", 1); }
    if (tick === 3) { MoneyModule.add_player_money("Player_2", 100); }
    if (tick <= 2) {
        if ((MoneyModule.get_player_money("Player_1") ?? 0) >= 100) { MoneyModule.add_player_money("Player_1", -100); }
        if ((MoneyModule.get_player_money("Player_2") ?? 0) >= 100) { MoneyModule.add_player_money("Player_2", -100); }
    }
}
