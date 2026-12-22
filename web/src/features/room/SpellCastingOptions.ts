import type { SpellSheet } from "../../protocol/generated/SpellSheet";

export class SpellCastingOptions {
    private readonly spellSlots: readonly number[];

    public constructor(spellSlots: readonly number[]) {
        this.spellSlots = spellSlots;
    }

    public levelsFor(spell: SpellSheet): number[] {
        if (spell.level === 0)
            return [0];

        const levels: number[] = [];
        for (let level: number = spell.level; level <= this.spellSlots.length; level += 1) {
            if ((this.spellSlots[level - 1] ?? 0) > 0)
                levels.push(level);
        }
        return levels;
    }

    public static targetCount(spell: SpellSheet, castingLevel: number): number {
        if (typeof spell.targeting !== "object" || !("creatures" in spell.targeting))
            return 1;
        return spell.targeting.creatures.count + (castingLevel - spell.level) * spell.additional_targets_per_level;
    }
}
