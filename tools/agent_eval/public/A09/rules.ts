let first = true;
let second = true;
export function leave(player: PlayerEnum): void {
    if (player === PlayerEnum.Player_1) { first = false; }
    if (player === PlayerEnum.Player_2) { first = false; }
}
export function grant(): void {
    if (first) { MoneyModule.add_player_money(PlayerEnum.Player_1, 60); first = false; }
    if (second) { MoneyModule.add_player_money(PlayerEnum.Player_2, 60); second = false; }
}
