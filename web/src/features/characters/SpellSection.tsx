import { useState, type Dispatch, type ReactElement, type SetStateAction } from "react";
import type { CharacterAllowances } from "../../protocol/generated/CharacterAllowances";
import type { CharacterChoices } from "../../protocol/generated/CharacterChoices";
import type { SpellSummary } from "../../protocol/generated/SpellSummary";
import type { CharacterDraftStore } from "./CharacterDraftStore";
import { ChoiceCheckbox } from "./ChoiceCheckbox";
import { SpellDescription } from "./SpellDescription";

export interface SpellSectionProperties {
    choices: CharacterChoices;
    allowances: CharacterAllowances;
    spells: SpellSummary[];
    draftStore: CharacterDraftStore;
}

export function SpellSection(properties: SpellSectionProperties): ReactElement | null {
    const { choices, allowances, draftStore }: SpellSectionProperties = properties;
    const [level, setLevel]: [number, Dispatch<SetStateAction<number>>] = useState<number>(0);
    const [searchText, setSearchText]: [string, Dispatch<SetStateAction<string>>] = useState<string>("");
    const [openSpellID, setOpenSpellID]: [string | null, Dispatch<SetStateAction<string | null>>] = useState<
        string | null
    >(null);

    if (allowances.cantrip_count === 0 && allowances.prepared_spell_count === 0)
        return null;

    const offeredSpellIDs: Set<string> = new Set<string>(allowances.offered_spell_ids);
    const alwaysPreparedNames: string[] = [];
    const shownSpells: SpellSummary[] = [];
    let chosenCantripCount: number = 0;
    let chosenSpellCount: number = 0;
    for (const spell of properties.spells) {
        const isChosen: boolean = choices.spell_ids.includes(spell.id);
        const isAlwaysPrepared: boolean = allowances.always_prepared_spell_ids.includes(spell.id);
        if (isAlwaysPrepared)
            alwaysPreparedNames.push(spell.display_name);
        if (isChosen && spell.level === 0)
            chosenCantripCount += 1;
        if (isChosen && spell.level > 0)
            chosenSpellCount += 1;
        const isMatch: boolean =
            spell.level === level && spell.display_name.toLowerCase().includes(searchText.toLowerCase());
        if (isMatch && offeredSpellIDs.has(spell.id) && !isAlwaysPrepared)
            shownSpells.push(spell);
    }

    const levels: number[] = [];
    for (let offeredLevel: number = 0; offeredLevel <= allowances.highest_spell_level; offeredLevel += 1)
        levels.push(offeredLevel);

    return (
        <section className="card">
            <h2>Spells</h2>
            <p className="hint">
                Cantrips: {chosenCantripCount} of {allowances.cantrip_count}. Prepared spells: {chosenSpellCount} of{" "}
                {allowances.prepared_spell_count}.
                {alwaysPreparedNames.length > 0 && ` Always prepared: ${alwaysPreparedNames.join(", ")}.`}
            </p>
            <div className="button-row" role="group" aria-label="Spell level">
                {levels.map((offeredLevel: number) => (
                    <button
                        key={offeredLevel}
                        type="button"
                        className={offeredLevel === level ? "small" : "small quiet"}
                        aria-pressed={offeredLevel === level}
                        onClick={(): void => setLevel(offeredLevel)}
                    >
                        {offeredLevel === 0 ? "Cantrips" : `Level ${offeredLevel}`}
                    </button>
                ))}
            </div>
            <input
                type="search"
                placeholder="Search"
                aria-label="Search spells"
                value={searchText}
                onChange={(event): void => setSearchText(event.target.value)}
            />
            <ul className="spell-list is-searchable">
                {shownSpells.map((spell: SpellSummary) => (
                    <li key={spell.id}>
                        <div className="spell-row">
                            <ChoiceCheckbox
                                isChosen={choices.spell_ids.includes(spell.id)}
                                onToggle={(): void => draftStore.toggle("spell_ids", spell.id)}
                            >
                                {spell.display_name}
                            </ChoiceCheckbox>
                            {spell.is_concentration && <span className="badge">Concentration</span>}
                            {spell.is_run_by_hand && <span className="badge">By hand</span>}
                            <button
                                type="button"
                                className="small quiet"
                                aria-expanded={openSpellID === spell.id}
                                onClick={(): void => setOpenSpellID(openSpellID === spell.id ? null : spell.id)}
                            >
                                Text
                            </button>
                        </div>
                        {openSpellID === spell.id && <SpellDescription spell={spell} />}
                    </li>
                ))}
            </ul>
        </section>
    );
}
