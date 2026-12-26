function settle(win: boolean, lose: boolean): int
    ensures result >= 0 && result <= 2;
    ensures !lose || result == 2;
    ensures lose || !win || result == 1;
{
    if (lose && !win) { return 2; }
    if (win) { return 1; }
    return 0;
}
