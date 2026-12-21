extend Team {
    hunt(): void {
        if (type(this.name) !== "string") {
            LoggerModule.error("Team:hunt", "name must be a string");
        }
        TeamAttackModule.hunt(this.name);
    }
}
