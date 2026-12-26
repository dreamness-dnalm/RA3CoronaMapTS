let rewarded = false;
frame {
    if (!rewarded && AreaModule.is_unit_in_area("guard", "Goal") === 1) {
        rewarded = true;
        MoneyModule.add_player_money(PlayerEnum.Player_1, 200);
    }
}
