import { reinforce } from "../gameplay/reinforcement";

const reinforcement = reinforce("miner_01", ThingEnum.SovietMiner, TeamEnum.Player_1, "Entry");
if (reinforcement === nil) {
    print("miner_01 creation failed");
}
