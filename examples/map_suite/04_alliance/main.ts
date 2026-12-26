function removeBase(name: string): void {
    const base = UnitHelper.get_unit_from_name(name);
    if (base !== nil) {
        base.kill();
    }
}
frame {
    if (GetFrame() === 8) {
        MoneyModule.set_player_money(PlayerEnum.Player_8, 8888);
        assert(MoneyModule.get_player_money(PlayerEnum.Player_8) === 8888);
        assert(MoneyModule.get_player_money(PlayerEnum.Player_1) === 10000);
    }
    if (GetFrame() === 60) {
        removeBase("BASE_FLAG_2");
        removeBase("BASE_FLAG_4");
        removeBase("BASE_FLAG_6");
    }
    if (GetFrame() === 74) {
        removeBase("BASE_FLAG_8");
    }
}
