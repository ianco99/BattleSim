import type { ReactElement } from "react";
import type { CharacterDraft } from "../../protocol/generated/CharacterDraft";
import type { CompendiumView } from "../../protocol/generated/CompendiumView";
import type { Edition } from "../../protocol/generated/Edition";
import type { CharacterDraftStore } from "./CharacterDraftStore";

export interface IdentitySectionProperties {
    draft: CharacterDraft;
    compendium: CompendiumView;
    draftStore: CharacterDraftStore;
    isEditionLocked: boolean;
}

interface EditionChoice {
    edition: Edition;
    displayName: string;
}

const editionChoices: readonly EditionChoice[] = [
    { edition: "srd-5.1", displayName: "2014 rules (SRD 5.1)" },
    { edition: "srd-5.2", displayName: "2024 rules (SRD 5.2)" },
];

const highestLevel: number = 20;

export function IdentitySection(properties: IdentitySectionProperties): ReactElement {
    const { draft, compendium, draftStore }: IdentitySectionProperties = properties;

    return (
        <section className="card">
            <h2>Character</h2>
            <label className="field">
                <span>Name</span>
                <input
                    value={draft.choices.name}
                    maxLength={60}
                    onChange={(event): void => draftStore.changeChoices({ name: event.target.value })}
                />
            </label>
            <fieldset className="edition-choice" disabled={properties.isEditionLocked}>
                <legend>Rules</legend>
                {editionChoices.map((choice: EditionChoice) => (
                    <label key={choice.edition}>
                        <input
                            type="radio"
                            name="edition"
                            checked={draft.edition === choice.edition}
                            onChange={(): void => draftStore.changeEdition(choice.edition)}
                        />
                        {choice.displayName}
                    </label>
                ))}
            </fieldset>
            <div className="field-row">
                <label className="field">
                    <span>Species</span>
                    <select
                        value={draft.choices.species_id}
                        onChange={(event): void => draftStore.changeSpecies(event.target.value)}
                    >
                        {compendium.species.map((species) => (
                            <option key={species.id} value={species.id}>
                                {species.display_name}
                            </option>
                        ))}
                    </select>
                </label>
                <label className="field">
                    <span>Class</span>
                    <select
                        value={draft.choices.class_id}
                        onChange={(event): void => draftStore.changeClass(event.target.value)}
                    >
                        {compendium.classes.map((characterClass) => (
                            <option key={characterClass.id} value={characterClass.id}>
                                {characterClass.display_name}
                            </option>
                        ))}
                    </select>
                </label>
                <label className="field">
                    <span>Level</span>
                    <input
                        type="number"
                        min={1}
                        max={highestLevel}
                        value={draft.choices.level}
                        onChange={(event): void =>
                            draftStore.changeChoices({
                                level: Math.min(highestLevel, Math.max(1, event.target.valueAsNumber || 1)),
                            })
                        }
                    />
                </label>
                <label className="field">
                    <span>Background</span>
                    <select
                        value={draft.choices.background_id ?? ""}
                        onChange={(event): void =>
                            draftStore.changeChoices({
                                background_id: event.target.value === "" ? null : event.target.value,
                                ability_score_increases: [],
                            })
                        }
                    >
                        <option value="">None</option>
                        {compendium.backgrounds.map((background) => (
                            <option key={background.id} value={background.id}>
                                {background.display_name}
                            </option>
                        ))}
                    </select>
                </label>
            </div>
        </section>
    );
}
