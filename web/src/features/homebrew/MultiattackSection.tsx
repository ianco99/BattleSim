import type { ReactElement } from "react";
import { NumberField } from "../../layout/NumberField";
import type { MonsterDefinition } from "../../protocol/generated/MonsterDefinition";
import type { MultiattackPart } from "../../protocol/generated/MultiattackPart";
import { ChoiceCheckbox } from "../characters/ChoiceCheckbox";
import type { HomebrewDraftStore } from "./HomebrewDraftStore";

export interface MultiattackSectionProperties {
    definition: MonsterDefinition;
    draftStore: HomebrewDraftStore;
}

const mostAttacks: number = 20;

export function MultiattackSection(properties: MultiattackSectionProperties): ReactElement {
    const { definition, draftStore }: MultiattackSectionProperties = properties;
    const parts: MultiattackPart[] = definition.multiattack;
    const optionNames: string[] = [];
    for (const attack of definition.attacks)
        optionNames.push(attack.name);
    for (const specialAction of definition.special_actions) {
        if (specialAction.cost === "action")
            optionNames.push(specialAction.name);
    }

    function optionsOf(part: MultiattackPart): string[] {
        const options: Set<string> = new Set<string>([...optionNames, ...part.option_names]);
        return [...options];
    }

    function changePart(partIndex: number, part: MultiattackPart): void {
        draftStore.changeDefinition({ multiattack: parts.with(partIndex, part) });
    }

    function toggleOption(partIndex: number, part: MultiattackPart, optionName: string): void {
        const chosenNames: string[] = part.option_names.filter((candidate: string) => candidate !== optionName);
        if (chosenNames.length === part.option_names.length)
            chosenNames.push(optionName);
        changePart(partIndex, { ...part, option_names: chosenNames });
    }

    return (
        <section className="card">
            <h2>Multiattack</h2>
            <p className="hint">Each line is a number of attacks, chosen freely among the ticked ones.</p>
            {parts.map((part: MultiattackPart, partIndex: number) => (
                <fieldset key={partIndex} className="homebrew-entry">
                    <NumberField
                        label="How many"
                        value={part.count}
                        minimum={1}
                        maximum={mostAttacks}
                        onChange={(count: number): void => changePart(partIndex, { ...part, count })}
                    />
                    <div className="choice-grid">
                        {optionsOf(part).map((optionName: string) => (
                            <ChoiceCheckbox
                                key={optionName}
                                isChosen={part.option_names.includes(optionName)}
                                onToggle={(): void => toggleOption(partIndex, part, optionName)}
                            >
                                {optionName}
                            </ChoiceCheckbox>
                        ))}
                    </div>
                    <div className="button-row">
                        <button
                            type="button"
                            className="quiet small"
                            onClick={(): void =>
                                draftStore.changeDefinition({ multiattack: parts.toSpliced(partIndex, 1) })
                            }
                        >
                            Remove this line
                        </button>
                    </div>
                </fieldset>
            ))}
            {optionNames.length > 0 && (
                <div className="button-row">
                    <button
                        type="button"
                        className="quiet"
                        onClick={(): void =>
                            draftStore.changeDefinition({
                                multiattack: [
                                    ...parts,
                                    {
                                        option_names: optionNames.slice(0, 1),
                                        count: 2,
                                        is_tradable_for_maneuver: false,
                                    },
                                ],
                            })
                        }
                    >
                        Add a line
                    </button>
                </div>
            )}
        </section>
    );
}
