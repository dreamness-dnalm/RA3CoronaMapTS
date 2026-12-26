export function settle(player: PlayerEnum, won: boolean, elite: boolean): void {
    if (won) {
        MoneyModule.add_player_money(player, 50);
        if (elite) { MoneyModule.add_player_money(player, 25); }
    }
}
