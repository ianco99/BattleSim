import type { ChangeEvent, ReactElement } from "react";
import { TextField } from "../../layout/TextField";
import type { BasicAction } from "../../protocol/generated/BasicAction";
import type { CreatureTrait } from "../../protocol/generated/CreatureTrait";
import type { ManualFeature } from "../../protocol/generated/ManualFeature";
import type { MonsterDefinition } from "../../protocol/generated/MonsterDefinition";
import { ChoiceCheckbox } from "../characters/ChoiceCheckbox";
import type { HomebrewDraftStore } from "./HomebrewDraftStore";
import { MonsterChoices, type PlainTrait } from "./MonsterChoices";

export interface TraitSectionProperties {
    definition: MonsterDefinition;
    draftStore: HomebrewDraftStore;
}

export function TraitSection(properties: TraitSectionProperties): ReactElement {
    const { definition, draftStore }: TraitSectionProperties = properties;
    const detailedTraits: CreatureTrait[] = definition.traits.filter(
        (creatureTrait: CreatureTrait) => typeof creatureTrait !== "string",
    );

    function toggleTrait(plainTrait: PlainTrait): void {
        const traits: CreatureTrait[] = definition.traits.filter(
            (candidate: CreatureTrait) => candidate !== plainTrait,
        );
        if (traits.length === definition.traits.length)
            traits.push(plainTrait);
        draftStore.changeDefinition({ traits });
    }

    function toggleBonusAction(basicAction: BasicAction): void {
        const options: BasicAction[] = definition.bonus_action_options.filter(
            (candidate: BasicAction) => candidate !== basicAction,
        );
        if (options.length === definition.bonus_action_options.length)
            options.push(basicAction);
        draftStore.changeDefinition({ bonus_action_options: options });
    }

    function changeNote(noteIndex: number, note: ManualFeature): void {
        draftStore.changeDefinition({ manual_features: definition.manual_features.with(noteIndex, note) });
    }

    return (
        <section className="card">
            <h2>Traits</h2>
            <div className="choice-grid">
                {MonsterChoices.plainTraits.map((plainTrait: PlainTrait) => (
                    <ChoiceCheckbox
                        key={plainTrait}
                        isChosen={definition.traits.includes(plainTrait)}
                        onToggle={(): void => toggleTrait(plainTrait)}
                    >
                        <span className="capitalized">{plainTrait.replaceAll("_", " ")}</span>
                    </ChoiceCheckbox>
                ))}
            </div>
            {detailedTraits.length > 0 && (
                <p className="hint">
                    It also has {detailedTraits.length} traits with numbers. Change them under "Everything as JSON".
                </p>
            )}
            <h3>As a bonus action it can</h3>
            <div className="choice-grid">
                {MonsterChoices.bonusActions.map((basicAction: BasicAction) => (
                    <ChoiceCheckbox
                        key={basicAction}
                        isChosen={definition.bonus_action_options.includes(basicAction)}
                        onToggle={(): void => toggleBonusAction(basicAction)}
                    >
                        <span className="capitalized">{basicAction}</span>
                    </ChoiceCheckbox>
                ))}
            </div>
            <h3>Notes for the DM</h3>
            {definition.manual_features.map((note: ManualFeature, noteIndex: number) => (
                <fieldset key={noteIndex} className="homebrew-entry">
                    <TextField
                        label="Name"
                        value={note.display_name}
                        onChange={(name: string): void => changeNote(noteIndex, { ...note, display_name: name })}
                    />
                    <label className="field">
                        <span>What it does</span>
                        <textarea
                            rows={2}
                            value={note.summary}
                            onChange={(event: ChangeEvent<HTMLTextAreaElement>): void =>
                                changeNote(noteIndex, { ...note, summary: event.target.value })
                            }
                        />
                    </label>
                    <div className="button-row">
                        <button
                            type="button"
                            className="quiet small"
                            onClick={(): void =>
                                draftStore.changeDefinition({
                                    manual_features: definition.manual_features.toSpliced(noteIndex, 1),
                                })
                            }
                        >
                            Remove this note
                        </button>
                    </div>
                </fieldset>
            ))}
            <div className="button-row">
                <button
                    type="button"
                    className="quiet"
                    onClick={(): void =>
                        draftStore.changeDefinition({
                            manual_features: [
                                ...definition.manual_features,
                                { display_name: "New trait", summary: "" },
                            ],
                        })
                    }
                >
                    Add a note
                </button>
            </div>
        </section>
    );
}
