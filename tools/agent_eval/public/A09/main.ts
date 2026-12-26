import { leave, grant } from "./rules";
frame {
    if (GetFrame() === 1) { leave(PlayerEnum.Player_2); }
    if (GetFrame() === 3) { grant(); }
}
