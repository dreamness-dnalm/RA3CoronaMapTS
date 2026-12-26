MoneyModule.set_player_money("Player_1", 500);
let tick = 0;
frame {
    tick += 1;
    if (tick === 2) { MoneyModule.add_player_money("Player_1", 25); }
}
