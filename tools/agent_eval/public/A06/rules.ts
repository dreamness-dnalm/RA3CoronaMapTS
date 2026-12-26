export function pay(player: PlayerEnum, amount: number): void {
    MoneyModule.add_player_money(player, "amount");
}
