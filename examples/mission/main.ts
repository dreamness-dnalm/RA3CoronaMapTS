import { Threshold as Gate, Rule, first as head } from "./rules";

type Label = (n: number) => string;
const label: Label = n => `Wave ${n}`;
const gate: Rule = new Gate(3);
const levels = [1, 2, 4];
levels[1]++;
const ready = FP.filter(levels, n => gate.allowed(n));
const labels = FP.map(ready, label);
assert(Gate.count() === 1 && head(labels) === "Wave 3");

function active(rule: Rule|nil): boolean {
    return rule?.allowed(3) ?? false;
}
assert(!active(nil) && active(gate));

frame {
    const wave = labels[GetFrame() - 1];
    switch (wave) {
        case "Wave 3": print(`Start ${wave}`); break;
        case "Wave 4": print(`End ${wave}`); break;
        default: break;
    }
}
