// Top-level state survives across frames.
let ticks = 0;
let fired = false;

frame {
    ticks++;
    if (!fired && ticks >= 3) {
        fired = true;
        print(`Ready at frame ${ticks}`);
    }
    assert(fired === (ticks >= 3));
}
