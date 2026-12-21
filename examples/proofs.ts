function damage(hp: number, amount: number): number
    requires hp >= 0;
    requires amount >= 0;
    ensures result >= 0;
    ensures result <= hp;
{
    return hp > amount ? hp - amount : 0;
}

prove rewardSafety(level: int)
    requires level >= 1;
    requires level <= 100;
{
    return level * 100 <= 10000;
}

function atWave(waves: int[], index: int): int
    requires index >= 0 && index < waves.length;
    ensures result == waves[index];
{
    return waves[index];
}

class PlayerResource {
    private money: int;
    invariant this.money >= 0;
    constructor() { this.money = 0; }
    spend(amount: int): void
        requires amount >= 0;
        requires amount <= this.money;
        ensures this.money == old(this.money) - amount;
    {
        this.money -= amount;
    }
}

function finish(): int
    ensures result == 100;
{
    let i = 0;
    while (i < 100)
        invariant i >= 0;
        invariant i <= 100;
        decreases 100 - i;
    {
        i++;
    }
    return i;
}

function setSlot(slot: int): void
    requires slot >= 1 && slot <= 6;
{
    TopButtonModule.set_button_enabled(slot, true);
}

function currentFrame(): int
    ensures result >= 0;
{
    return GetFrame();
}

model Mission {
    state Lobby initial;
    state Playing { gameStarted };
    state Won { gameFinished, gameVictory };
    state Lost { gameFinished, gameDefeat };
    transition Lobby -> Playing;
    transition Playing -> Won;
    transition Playing -> Lost;
    prove always { !(gameVictory && gameDefeat); }
    prove next { Lobby implies Playing; }
    prove eventually { gameStarted implies gameFinished; }
}

assert(damage(5, 7) === 0);
assert(atWave([1, 2], 1) === 2);
assert(finish() === 100);
const resources = new PlayerResource();
resources.spend(0);
