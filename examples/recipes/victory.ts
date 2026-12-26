let finished = false;
frame {
    if (!finished) {
        if (AreaModule.is_unit_in_area("guard", "Goal") === 1) {
            finished = true;
            GameModule.game_over_with_victory_screen();
        } else if (GetFrame() >= 900) {
            finished = true;
            GameModule.game_over_with_defeat_screen();
        }
    }
}
