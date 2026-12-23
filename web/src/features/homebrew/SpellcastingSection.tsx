import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { NumberField } from "../../layout/NumberField";
import { SelectField } from "../../layout/SelectField";
import type { Ability } from "../../protocol/generated/Ability";
import type { InnateCastingDefinition } from "../../protocol/generated/InnateCastingDefinition";
import type { MonsterDefinition } from "../../protocol/generated/MonsterDefinition";
import type { MonsterSpellcasting } from "../../protocol/generated/MonsterSpellcasting";
import type { SpellSummary } from "../../protocol/generated/SpellSummary";
import { ChoiceCheckbox } from "../characters/ChoiceCheckbox";
import type { HomebrewDraftStore } from "./HomebrewDraftStore";
import { MonsterChoices } from "./MonsterChoices";

export interface SpellcastingSectionProperties {
    definition: MonsterDefinition;
    spells: readonly SpellSummary[];
    draftStore: HomebrewDraftStore;
}

const longestResultList: number = 12;
const highestCasterLevel: number = 30;
const highestSlotLevel: number = 9;
const mostSlots: number = 20;
const mostUses: number = 20;

export function SpellcastingSection(properties: SpellcastingSectionProperties): ReactElement {
    const { definition, spells, draftStore }: SpellcastingSectionProperties = properties;
    const spellcasting: MonsterSpellcasting | null = definition.spellcasting;
    const [searchText, setSearchText]: [string, Dispatch<SetStateAction<string>>] = useState<string>("");

    function change(changes: Partial<MonsterSpellcasting>): void {
        if (spellcasting !== null)
            draftStore.changeDefinition({ spellcasting: { ...spellcasting, ...changes } });
    }

    if (spellcasting === null)
        return (
            <section className="card">
                <h2>Spellcasting</h2>
                <ChoiceCheckbox
                    isChosen={false}
                    onToggle={(): void =>
                        draftStore.changeDefinition({
                            spellcasting: {
                                ability: "charisma",
                                caster_level: 1,
                                spell_slots: [],
                                spell_ids: [],
                                innate_castings: [],
                            },
                        })
                    }
                >
                    It casts spells
                </ChoiceCheckbox>
            </section>
        );

    const nameBySpellID: Map<string, string> = new Map<string, string>();
    for (const spell of spells)
        nameBySpellID.set(spell.id, spell.display_name);
    const wantedText: string = searchText.trim().toLowerCase();
    const matchingSpells: SpellSummary[] =
        wantedText === ""
            ? []
            : spells.filter((spell: SpellSummary) => spell.display_name.toLowerCase().includes(wantedText));
    const slotLevels: number[] = Array.from({ length: highestSlotLevel }, (_: unknown, index: number) => index);

    function changeSlots(slotIndex: number, slotCount: number, currentSlots: readonly number[]): void {
        const slots: number[] = [];
        for (const index of slotLevels)
            slots.push(index === slotIndex ? slotCount : (currentSlots[index] ?? 0));
        while (slots.length > 0 && slots.at(-1) === 0)
            slots.pop();
        change({ spell_slots: slots });
    }

    return (
        <section className="card">
            <h2>Spellcasting</h2>
            <ChoiceCheckbox
                isChosen={true}
                onToggle={(): void => draftStore.changeDefinition({ spellcasting: null })}
            >
                It casts spells
            </ChoiceCheckbox>
            <div className="field-row">
                <SelectField
                    label="Ability"
                    value={spellcasting.ability}
                    options={MonsterChoices.abilities}
                    onChange={(ability: Ability): void => change({ ability })}
                />
                <NumberField
                    label="Caster level"
                    value={spellcasting.caster_level}
                    minimum={1}
                    maximum={highestCasterLevel}
                    onChange={(casterLevel: number): void => change({ caster_level: casterLevel })}
                />
            </div>
            <details>
                <summary>Spell slots</summary>
                <div className="ability-grid">
                    {slotLevels.map((slotIndex: number) => (
                        <NumberField
                            key={slotIndex}
                            label={`Level ${slotIndex + 1}`}
                            value={spellcasting.spell_slots[slotIndex] ?? 0}
                            minimum={0}
                            maximum={mostSlots}
                            onChange={(slotCount: number): void =>
                                changeSlots(slotIndex, slotCount, spellcasting.spell_slots)
                            }
                        />
                    ))}
                </div>
            </details>
            <ul className="spell-list">
                {spellcasting.spell_ids.map((spellID: string, spellIndex: number) => (
                    <li key={spellID} className="spell-row">
                        <span>{nameBySpellID.get(spellID) ?? spellID}</span>
                        <span className="hint">cantrip or spell slot</span>
                        <button
                            type="button"
                            className="quiet small"
                            onClick={(): void =>
                                change({ spell_ids: spellcasting.spell_ids.toSpliced(spellIndex, 1) })
                            }
                        >
                            Remove
                        </button>
                    </li>
                ))}
                {spellcasting.innate_castings.map((casting: InnateCastingDefinition, castingIndex: number) => (
                    <li key={`${casting.spell_id}-innate`} className="spell-row">
                        <span>{nameBySpellID.get(casting.spell_id) ?? casting.spell_id}</span>
                        <NumberField
                            label="Uses per day (0: at will)"
                            value={casting.daily_uses ?? 0}
                            minimum={0}
                            maximum={mostUses}
                            onChange={(uses: number): void =>
                                change({
                                    innate_castings: spellcasting.innate_castings.with(castingIndex, {
                                        ...casting,
                                        daily_uses: uses === 0 ? null : uses,
                                    }),
                                })
                            }
                        />
                        <button
                            type="button"
                            className="quiet small"
                            onClick={(): void =>
                                change({
                                    innate_castings: spellcasting.innate_castings.toSpliced(castingIndex, 1),
                                })
                            }
                        >
                            Remove
                        </button>
                    </li>
                ))}
            </ul>
            <input
                type="search"
                placeholder="Search a spell to add"
                aria-label="Search a spell to add"
                value={searchText}
                onChange={(event: ChangeEvent<HTMLInputElement>): void => setSearchText(event.target.value)}
            />
            <ul className="spell-list">
                {matchingSpells.slice(0, longestResultList).map((spell: SpellSummary) => (
                    <li key={spell.id} className="spell-row">
                        <span>
                            {spell.display_name} <span className="hint">level {spell.level}</span>
                        </span>
                        <button
                            type="button"
                            className="quiet small"
                            disabled={spellcasting.spell_ids.includes(spell.id)}
                            onClick={(): void => change({ spell_ids: [...spellcasting.spell_ids, spell.id] })}
                        >
                            With slots
                        </button>
                        <button
                            type="button"
                            className="quiet small"
                            disabled={spellcasting.innate_castings.some(
                                (casting: InnateCastingDefinition) => casting.spell_id === spell.id,
                            )}
                            onClick={(): void =>
                                change({
                                    innate_castings: [
                                        ...spellcasting.innate_castings,
                                        { spell_id: spell.id, casting_level: null, daily_uses: null },
                                    ],
                                })
                            }
                        >
                            Without slots
                        </button>
                    </li>
                ))}
            </ul>
        </section>
    );
}
