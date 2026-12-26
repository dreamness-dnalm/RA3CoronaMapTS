const nextClaim: Record<string, number> = {};

export function claimReward(player: PlayerEnum, amount: number, cooldownFrames: number): boolean {
    const now = GetFrame();
    if (amount <= 0 || cooldownFrames < 1 || now < (nextClaim[player] ?? 0)) {
        return false;
    }
    nextClaim[player] = now + cooldownFrames;
    MoneyModule.add_player_money(player, amount);
    return true;
}
