import type { ReactElement } from "react";
import { SelectField } from "../../layout/SelectField";
import type { ConditionKind } from "../../protocol/generated/ConditionKind";
import type { Effect } from "../../protocol/generated/Effect";
import type { SavingThrow } from "../../protocol/generated/SavingThrow";
import { DurationChoices, type DurationName } from "./DurationChoices";
import { MonsterChoices } from "./MonsterChoices";
import { SavingThrowFields } from "./SavingThrowFields";

export interface ConditionEffectEditorProperties {
    condition: Extract<Effect, { apply_condition: unknown }>["apply_condition"];
    onChange: (effect: Effect) => void;
}

export function ConditionEffectEditor(properties: ConditionEffectEditorProperties): ReactElement {
    const { condition, onChange }: ConditionEffectEditorProperties = properties;
    const durationName: DurationName = DurationChoices.nameOf(condition.duration);
    const savingThrow: SavingThrow | null =
        typeof condition.duration !== "string" && "until_saved" in condition.duration
            ? condition.duration.until_saved.saving_throw
            : null;

    return (
        <div className="field-row">
            <SelectField
                label="Condition"
                value={condition.condition}
                options={MonsterChoices.conditions}
                onChange={(kind: ConditionKind): void =>
                    onChange({
                        apply_condition: {
                            condition: kind,
                            duration:
                                kind === "grappled"
                                    ? { until_escaped: { difficulty_class: null } }
                                    : condition.duration,
                        },
                    })
                }
            />
            <SelectField
                label="Lasts"
                value={durationName}
                options={DurationChoices.namesWith(durationName)}
                onChange={(name: DurationName): void =>
                    onChange({
                        apply_condition: { ...condition, duration: DurationChoices.create(name, condition.duration) },
                    })
                }
            />
            {savingThrow !== null && (
                <SavingThrowFields
                    savingThrow={savingThrow}
                    onChange={(changedSavingThrow: SavingThrow): void =>
                        onChange({
                            apply_condition: {
                                ...condition,
                                duration: DurationChoices.untilSaved(changedSavingThrow),
                            },
                        })
                    }
                />
            )}
        </div>
    );
}
