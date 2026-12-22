import "../context/main";
const tank = "Mod_Tank";
prove resourcesAvailable() {
    return MapFacts.hasThing("Mod_Tank") && !MapFacts.hasThing("RemovedTank");
}
UIModule.show_unit_intro(tank);
