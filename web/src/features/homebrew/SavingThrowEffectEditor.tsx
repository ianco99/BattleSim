import type { ChangeEvent, ReactElement } from "react";
import type { Effect } from "../../protocol/generated/Effect";
import type { SavingThrow } from "../../protocol/generated/SavingThrow";
import { EffectListEditor } from "./EffectListEditor";
import { SavingThrowFields } from "./SavingThrowFields";

export interface SavingThrowEffectEditorProperties {
    requirement: Extract<Effect, { require_saving_throw: unknown }>["require_saving_throw"];
    onChange: (effect: Effect) => void;
}

export function SavingThrowEffectEditor(properties: SavingThrowEffectEditorProperties): ReactElement {
    const { requirement, onChange }: SavingThrowEffectEditorProperties = properties;

    return (
        <div className="saving-throw-effect">
            <div className="field-row">
                <SavingThrowFields
                    savingThrow={requirement.saving_throw}
                    onChange={(savingThrow: SavingThrow): void =>
                        onChange({ require_saving_throw: { ...requirement, saving_throw: savingThrow } })
                    }
                />
            </div>
            <label className="choice">
                <input
                    type="checkbox"
                    checked={requirement.is_damage_halved_on_success}
                    onChange={(event: ChangeEvent<HTMLInputElement>): void =>
                        onChange({
                            require_saving_throw: {
                                ...requirement,
                                is_damage_halved_on_success: event.target.checked,
                            },
                        })
                    }
                />
                <span>Half damage on a success</span>
            </label>
            <span className="hint">On a failed saving throw:</span>
            <EffectListEditor
                effects={requirement.failure_effects}
                canRequireSavingThrow={false}
                onChange={(failureEffects: Effect[]): void =>
                    onChange({ require_saving_throw: { ...requirement, failure_effects: failureEffects } })
                }
            />
        </div>
    );
}
