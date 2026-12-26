import { bindTopButton } from "../gameplay/top-button";

function clicked(event: MapEvent): void {
    print("slot 1");
}
bindTopButton(PlayerEnum.Player_1, 1, "ReplaceTexture", "Deploy", clicked);
