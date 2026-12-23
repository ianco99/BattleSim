import type { SpellSheet } from "../../protocol/generated/SpellSheet";

export class SpellCastingOptions {
    private readonly castableLevelsOfEachSpell: readonly (readonly number[])[];

    public constructor(castableLevelsOfEachSpell: readonly (readonly number[])[]) {
        this.castableLevelsOfEachSpell = castableLevelsOfEachSpell;
    }

    public levelsFor(spell: SpellSheet): readonly number[] {
        return this.castableLevelsOfEachSpell[spell.spell_index] ?? [];
    }

    public static targetCount(spell: SpellSheet, castingLevel: number): number {
        if (typeof spell.targeting !== "object" || !("creatures" in spell.targeting))
            return 1;
        return spell.targeting.creatures.count + (castingLevel - spell.level) * spell.additional_targets_per_level;
    }
}
