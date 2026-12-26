import { reinforce } from "../gameplay/reinforcement";

function deploy(name: string): void {
    const unit = reinforce(name, ThingEnum.SovietMiner, TeamEnum.Player_2, "Entry");
    if (unit === nil) {
        print("wave failed", name);
    }
}
frame {
    if (GetFrame() === 30) {
        deploy("wave_one");
    } else if (GetFrame() === 60) {
        deploy("wave_two");
    }
}
