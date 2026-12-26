export function notify(player: PlayerEnum): void {
    MoneyModule.add_player_money(player, 75);
}
