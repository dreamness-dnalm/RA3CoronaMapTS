import { ticks } from "./clock";
export function pay(): void {
    if (ticks % 15 === 0) {
        MoneyModule.add_player_money(PlayerEnum.Player_1, 100);
    }
}
