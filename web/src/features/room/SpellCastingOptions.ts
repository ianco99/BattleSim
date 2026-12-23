import type { SpellSheet } from "../../protocol/generated/SpellSheet";

export class SpellCastingOptions {
    private static readonly highestLevel: number = 9;

    private readonly castableLevelsOfEachSpell: readonly (readonly number[])[];
    private readonly isIgnoringLimits: boolean;

    public constructor(castableLevelsOfEachSpell: readonly (readonly number[])[], isIgnoringLimits: boolean) {
        this.castableLevelsOfEachSpell = castableLevelsOfEachSpell;
        this.isIgnoringLimits = isIgnoringLimits;
    }

    public levelsFor(spell: SpellSheet): readonly number[] {
        if (!this.isIgnoringLimits)
            return this.castableLevelsOfEachSpell[spell.spell_index] ?? [];
        if (spell.level === 0)
            return [0];
        const levels: number[] = [];
        for (let level: number = spell.level; level <= SpellCastingOptions.highestLevel; level++)
            levels.push(level);
        return levels;
    }

    public worthwhileLevelsFor(spell: SpellSheet): readonly number[] {
        const levels: readonly number[] = this.levelsFor(spell);
        return spell.is_stronger_at_higher_levels ? levels : levels.slice(0, 1);
    }

    public static targetCount(spell: SpellSheet, castingLevel: number): number {
        if (typeof spell.targeting !== "object" || !("creatures" in spell.targeting))
            return 1;
        return spell.targeting.creatures.count + (castingLevel - spell.level) * spell.additional_targets_per_level;
    }
}
