import { claimReward } from "../gameplay/cooldown";

MoneyModule.set_player_money(PlayerEnum.Player_1, 0);
MoneyModule.set_player_money(PlayerEnum.Player_2, 0);
frame {
    if (GetFrame() === 1) {
        claimReward(PlayerEnum.Player_1, 0, 10);
        claimReward(PlayerEnum.Player_2, 50, 3);
    }
    claimReward(PlayerEnum.Player_1, 100, 2);
    claimReward(PlayerEnum.Player_2, 50, 3);
}
