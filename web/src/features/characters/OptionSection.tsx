import type { ReactElement } from "react";
import type { CharacterChoices } from "../../protocol/generated/CharacterChoices";
import type { OfferedOption } from "../../protocol/generated/OfferedOption";
import type { OptionGroup } from "../../protocol/generated/OptionGroup";
import type { CharacterDraftStore } from "./CharacterDraftStore";
import { ChoiceCheckbox } from "./ChoiceCheckbox";

export interface OptionSectionProperties {
    choices: CharacterChoices;
    optionGroups: OptionGroup[];
    draftStore: CharacterDraftStore;
}

export function OptionSection(properties: OptionSectionProperties): ReactElement | null {
    if (properties.optionGroups.length === 0)
        return null;

    return (
        <section className="card">
            <h2>Options</h2>
            {properties.optionGroups.map((optionGroup: OptionGroup) => (
                <div key={optionGroup.feature_name} className="option-group">
                    <h3>{optionGroup.feature_name}</h3>
                    <p className="hint">
                        Chosen: {optionGroup.chosen_count} of {optionGroup.allowed_count}
                    </p>
                    {optionGroup.choices.map((option: OfferedOption) => (
                        <ChoiceCheckbox
                            key={option.id}
                            isChosen={properties.choices.option_ids.includes(option.id)}
                            onToggle={(): void => properties.draftStore.toggle("option_ids", option.id)}
                        >
                            <strong>{option.display_name}.</strong> {option.summary}
                        </ChoiceCheckbox>
                    ))}
                </div>
            ))}
        </section>
    );
}
