import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";
import type { CombatantSheet } from "../../protocol/generated/CombatantSheet";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { SpellSheet } from "../../protocol/generated/SpellSheet";
import { useStore } from "../../services/useStore";
import { useRoom, type OpenRoom } from "./RoomContext";
import { SpellCastingOptions } from "./SpellCastingOptions";

export interface SpellMenuProperties {
    combatant: CombatantView;
    sheet: CombatantSheet;
}

export function SpellMenu(properties: SpellMenuProperties): ReactElement {
    const { toolStore }: OpenRoom = useRoom();
    const combatant: CombatantView = properties.combatant;
    const options: SpellCastingOptions = new SpellCastingOptions(
        combatant.private?.castable_levels_of_each_spell ?? [],
        useStore(toolStore).isIgnoringLimits,
    );
    const [spellIndex, setSpellIndex]: [number | null, Dispatch<SetStateAction<number | null>>] = useState<
        number | null
    >(null);
    const [chosenLevel, setChosenLevel]: [number | null, Dispatch<SetStateAction<number | null>>] = useState<
        number | null
    >(null);
    const castableSpells: SpellSheet[] = properties.sheet.stat_block.spells.filter(
        (spell: SpellSheet) => spell.is_castable_in_battle && spell.casting_time !== "reaction",
    );
    const spell: SpellSheet | undefined = castableSpells.find(
        (candidate: SpellSheet) => candidate.spell_index === spellIndex,
    );
    const levels: readonly number[] = spell === undefined ? [] : options.levelsFor(spell);
    const castingLevel: number | undefined =
        chosenLevel !== null && levels.includes(chosenLevel) ? chosenLevel : levels[0];

    function needsNoAim(chosenSpell: SpellSheet): boolean {
        return chosenSpell.targeting === "self" || chosenSpell.repeat?.is_idle_when_cast === true;
    }

    function castOnOneself(chosenSpell: SpellSheet, level: number): void {
        void toolStore.submit({
            cast_spell: {
                caster_id: combatant.id,
                spell_index: chosenSpell.spell_index,
                casting_level: level,
                aim: "oneself",
            },
        });
    }

    function cast(chosenSpell: SpellSheet, level: number): void {
        if (needsNoAim(chosenSpell)) {
            castOnOneself(chosenSpell, level);
            return;
        }
        toolStore.startAiming({
            combatantID: combatant.id,
            name: chosenSpell.name,
            action: { kind: "spell", spellIndex: chosenSpell.spell_index, castingLevel: level },
            targeting: chosenSpell.targeting,
            normalRangeInFeet: chosenSpell.range_in_feet,
            longestRangeInFeet: chosenSpell.range_in_feet,
            maximumCount: SpellCastingOptions.targetCount(chosenSpell, level),
        });
    }

    function choose(event: ChangeEvent<HTMLSelectElement>): void {
        const chosenIndex: number | null = event.target.value === "" ? null : Number(event.target.value);
        const chosenSpell: SpellSheet | undefined = castableSpells.find(
            (candidate: SpellSheet) => candidate.spell_index === chosenIndex,
        );
        setSpellIndex(chosenIndex);
        setChosenLevel(null);
        toolStore.cancel();
        if (chosenSpell === undefined || needsNoAim(chosenSpell))
            return;
        const lowestLevel: number | undefined = options.levelsFor(chosenSpell)[0];
        if (lowestLevel !== undefined)
            cast(chosenSpell, lowestLevel);
    }

    function chooseLevel(event: ChangeEvent<HTMLSelectElement>): void {
        const level: number = Number(event.target.value);
        setChosenLevel(level);
        if (spell !== undefined && !needsNoAim(spell))
            cast(spell, level);
    }

    return (
        <div className="spell-menu">
            <select
                aria-label="Spell"
                value={spellIndex ?? ""}
                onChange={choose}
            >
                <option value="">Cast a spell…</option>
                {castableSpells.map((candidate: SpellSheet) => (
                    <option
                        key={candidate.spell_index}
                        value={candidate.spell_index}
                        disabled={options.levelsFor(candidate).length === 0}
                    >
                        {candidate.level === 0 ? "cantrip" : `level ${candidate.level}`} – {candidate.name}
                        {candidate.casting_time === "bonus action" ? " (bonus action)" : ""}
                        {candidate.innate_uses === null ? "" : ` (${candidate.innate_uses})`}
                        {candidate.is_run_by_hand ? " (by hand)" : ""}
                    </option>
                ))}
            </select>
            {spell !== undefined && spell.level > 0 && levels.length > 0 && (
                <select
                    aria-label="Casting level"
                    value={castingLevel}
                    onChange={chooseLevel}
                >
                    {levels.map((level: number) => (
                        <option key={level} value={level}>
                            at level {level}
                        </option>
                    ))}
                </select>
            )}
            {spell !== undefined && castingLevel !== undefined && (
                <button type="button" className="small" onClick={(): void => cast(spell, castingLevel)}>
                    {needsNoAim(spell) ? "Cast" : "Aim"}
                </button>
            )}
            {spell?.repeat?.targets === "any" && !needsNoAim(spell) && castingLevel !== undefined && (
                <button
                    type="button"
                    className="quiet small"
                    title="Casts it without attacking yet"
                    onClick={(): void => castOnOneself(spell, castingLevel)}
                >
                    Cast only
                </button>
            )}
            {spell !== undefined && (
                <span className="hint spell-summary">
                    {[spell.range, spell.resolution, spell.effects, spell.is_concentration ? "concentration" : ""]
                        .filter((text: string) => text !== "")
                        .join(" · ")}
                </span>
            )}
        </div>
    );
}
