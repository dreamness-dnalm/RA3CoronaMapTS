export namespace AttributeModifierModule {
    export let __attributeModifierObjectCache: table = {};

    export function add_modifier(unit: SystemUnitTable, modifiers: AttributeModifierEnum | AttributeModifierEnum[], frames: number | nil): void {
        if (type(unit) !== "table") {
            LoggerModule.error("AttributeModifierModule.add_Modifier", "unit_table should be table");
            return;
        }
        if (type(modifiers) === "string") {
            if (frames !== nil && frames > 0) {
                ObjectLoadAttributeModifier(unit, modifiers, frames);
            } else {
                ObjectLoadAttributeModifier(unit, modifiers);
            }
        } else if (type(modifiers) === "table") {
            for (const modifier of modifiers) {
                if (frames !== nil && frames > 0) {
                    ObjectLoadAttributeModifier(unit, modifier, frames);
                } else {
                    ObjectLoadAttributeModifier(unit, modifier);
                }
            }
        } else {
            LoggerModule.error("AttributeModifierModule.add_Modifier", "modifiers should be table or string");
        }
    }

    export function remove_modifier(unit: SystemUnitTable, modifiers: AttributeModifierEnum | AttributeModifierEnum[]): void {
        if (type(unit) !== "table") {
            LoggerModule.error("AttributeModifierModule.remove_modifier", "unit_table should be table");
            return;
        }
        if (type(modifiers) === "string") {
            ObjectUnloadAttributeModifier(unit, modifiers);
        } else if (type(modifiers) === "table") {
            for (const modifier of modifiers) { ObjectUnloadAttributeModifier(unit, modifier); }
        } else {
            LoggerModule.error("AttributeModifierModule.remove_modifier", "modifiers should be table or string");
        }
    }
}
