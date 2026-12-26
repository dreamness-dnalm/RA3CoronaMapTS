import { ticks } from "./clock";
import { pay } from "./income";

MoneyModule.set_player_money(PlayerEnum.Player_1, 500);
frame {
    assert(ticks === GetFrame());
    pay();
}
