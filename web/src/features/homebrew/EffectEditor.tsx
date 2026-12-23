import type { ReactElement } from "react";
import { NumberField } from "../../layout/NumberField";
import { SelectField } from "../../layout/SelectField";
import { TextField } from "../../layout/TextField";
import type { DamageType } from "../../protocol/generated/DamageType";
import type { Effect } from "../../protocol/generated/Effect";
import { ConditionEffectEditor } from "./ConditionEffectEditor";
import { MonsterChoices } from "./MonsterChoices";
import { SavingThrowEffectEditor } from "./SavingThrowEffectEditor";

export interface EffectEditorProperties {
    effect: Effect;
    onChange: (effect: Effect) => void;
}

export function EffectEditor(properties: EffectEditorProperties): ReactElement {
    const { effect, onChange }: EffectEditorProperties = properties;
    if (typeof effect !== "string") {
        if ("damage" in effect)
            return (
                <div className="field-row">
                    <TextField
                        label="Damage dice"
                        value={effect.damage.dice}
                        placeholder="2d6+3"
                        onChange={(dice: string): void => onChange({ damage: { ...effect.damage, dice } })}
                    />
                    <SelectField
                        label="Damage type"
                        value={effect.damage.damage_type}
                        options={MonsterChoices.damageTypes}
                        onChange={(damageType: DamageType): void =>
                            onChange({ damage: { ...effect.damage, damage_type: damageType } })
                        }
                    />
                </div>
            );
        if ("heal" in effect)
            return (
                <TextField
                    label="Healing dice"
                    value={effect.heal.dice}
                    placeholder="2d8+2"
                    onChange={(dice: string): void => onChange({ heal: { dice } })}
                />
            );
        if ("push" in effect)
            return (
                <NumberField
                    label="Pushes this many feet"
                    value={effect.push.distance_in_feet}
                    minimum={5}
                    maximum={200}
                    onChange={(distance: number): void => onChange({ push: { distance_in_feet: distance } })}
                />
            );
        if ("pull" in effect)
            return (
                <NumberField
                    label="Pulls this many feet"
                    value={effect.pull.distance_in_feet}
                    minimum={5}
                    maximum={200}
                    onChange={(distance: number): void => onChange({ pull: { distance_in_feet: distance } })}
                />
            );
        if ("apply_condition" in effect)
            return <ConditionEffectEditor condition={effect.apply_condition} onChange={onChange} />;
        if ("require_saving_throw" in effect)
            return <SavingThrowEffectEditor requirement={effect.require_saving_throw} onChange={onChange} />;
    }
    return (
        <div className="field">
            <span>Change this effect under "Everything as JSON"</span>
            <code className="effect-code">{JSON.stringify(effect)}</code>
        </div>
    );
}
