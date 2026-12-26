export function delayed(target: Unit): void {
    target.set_health(60);
    MoneyModule.add_player_money(PlayerEnum.Player_1, 30);
}
