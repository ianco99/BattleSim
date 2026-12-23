import type { ReactElement } from "react";
import { NumberField } from "../../layout/NumberField";
import { SelectField } from "../../layout/SelectField";
import type { Ability } from "../../protocol/generated/Ability";
import type { SavingThrow } from "../../protocol/generated/SavingThrow";
import { MonsterChoices } from "./MonsterChoices";

export interface SavingThrowFieldsProperties {
    savingThrow: SavingThrow;
    onChange: (savingThrow: SavingThrow) => void;
}

const highestDifficultyClass: number = 40;

export function SavingThrowFields(properties: SavingThrowFieldsProperties): ReactElement {
    const { savingThrow, onChange }: SavingThrowFieldsProperties = properties;

    return (
        <>
            <SelectField
                label="Saving throw"
                value={savingThrow.ability}
                options={MonsterChoices.abilities}
                onChange={(ability: Ability): void => onChange({ ...savingThrow, ability })}
            />
            <NumberField
                label="DC"
                value={savingThrow.difficulty_class}
                minimum={1}
                maximum={highestDifficultyClass}
                onChange={(difficultyClass: number): void =>
                    onChange({ ...savingThrow, difficulty_class: difficultyClass })
                }
            />
        </>
    );
}
