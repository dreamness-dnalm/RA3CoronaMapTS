import { ticks } from "./state";
import { current } from "./read";
frame {
    assert(current() === GetFrame());
    assert(ticks === GetFrame());
}
