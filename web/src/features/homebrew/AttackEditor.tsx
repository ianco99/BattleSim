import type { ReactElement } from "react";
import { NumberField } from "../../layout/NumberField";
import { SelectField } from "../../layout/SelectField";
import { TextField } from "../../layout/TextField";
import type { Ability } from "../../protocol/generated/Ability";
import type { AttackBonus } from "../../protocol/generated/AttackBonus";
import type { AttackDefinition } from "../../protocol/generated/AttackDefinition";
import type { AttackRange } from "../../protocol/generated/AttackRange";
import type { Effect } from "../../protocol/generated/Effect";
import { EffectListEditor } from "./EffectListEditor";
import { MonsterChoices } from "./MonsterChoices";

export interface AttackEditorProperties {
    attack: AttackDefinition;
    onChange: (attack: AttackDefinition) => void;
    onRemove: () => void;
}

type RangeName = "melee" | "ranged";
type BonusName = Ability | "a fixed number";

const rangeNames: readonly RangeName[] = ["melee", "ranged"];
const fixedBonus: BonusName = "a fixed number";
const bonusNames: readonly BonusName[] = [...MonsterChoices.abilities, fixedBonus];
const longestDistance: number = 1000;
const highestBonus: number = 30;

export function AttackEditor(properties: AttackEditorProperties): ReactElement {
    const { attack, onChange }: AttackEditorProperties = properties;
    const range: AttackRange = attack.range;
    const attackBonus: AttackBonus = attack.attack_bonus;

    function changeRange(rangeName: RangeName): void {
        const changedRange: AttackRange =
            rangeName === "melee"
                ? { melee: { reach_in_feet: 5 } }
                : { ranged: { normal_range_in_feet: 60, long_range_in_feet: 120 } };
        onChange({ ...attack, range: changedRange });
    }

    function changeBonus(bonusName: BonusName): void {
        const changedBonus: AttackBonus =
            bonusName === "a fixed number"
                ? { set: { value: 5 } }
                : { calculated: { ability: bonusName, is_proficient: true, extra_bonus: 0 } };
        onChange({ ...attack, attack_bonus: changedBonus });
    }

    return (
        <fieldset className="homebrew-entry">
            <legend>{attack.name}</legend>
            <div className="field-row">
                <TextField
                    label="Name"
                    value={attack.name}
                    onChange={(name: string): void => onChange({ ...attack, name })}
                />
                <SelectField
                    label="Kind"
                    value={"melee" in range ? "melee" : "ranged"}
                    options={rangeNames}
                    onChange={changeRange}
                />
                {"melee" in range ? (
                    <NumberField
                        label="Reach in feet"
                        value={range.melee.reach_in_feet}
                        minimum={5}
                        maximum={longestDistance}
                        onChange={(reach: number): void =>
                            onChange({ ...attack, range: { melee: { reach_in_feet: reach } } })
                        }
                    />
                ) : (
                    <>
                        <NumberField
                            label="Range in feet"
                            value={range.ranged.normal_range_in_feet}
                            minimum={5}
                            maximum={longestDistance}
                            onChange={(normalRange: number): void =>
                                onChange({
                                    ...attack,
                                    range: { ranged: { ...range.ranged, normal_range_in_feet: normalRange } },
                                })
                            }
                        />
                        <NumberField
                            label="Long range"
                            value={range.ranged.long_range_in_feet}
                            minimum={5}
                            maximum={longestDistance}
                            onChange={(longRange: number): void =>
                                onChange({
                                    ...attack,
                                    range: { ranged: { ...range.ranged, long_range_in_feet: longRange } },
                                })
                            }
                        />
                    </>
                )}
                <SelectField
                    label="Attack bonus from"
                    value={"set" in attackBonus ? fixedBonus : attackBonus.calculated.ability}
                    options={bonusNames}
                    onChange={changeBonus}
                />
                {"set" in attackBonus && (
                    <NumberField
                        label="Bonus"
                        value={attackBonus.set.value}
                        minimum={-highestBonus}
                        maximum={highestBonus}
                        onChange={(value: number): void => onChange({ ...attack, attack_bonus: { set: { value } } })}
                    />
                )}
            </div>
            <span className="hint">On a hit:</span>
            <EffectListEditor
                effects={attack.hit_effects}
                canRequireSavingThrow={true}
                onChange={(hitEffects: Effect[]): void => onChange({ ...attack, hit_effects: hitEffects })}
            />
            <div className="button-row">
                <button type="button" className="quiet small" onClick={properties.onRemove}>
                    Remove this attack
                </button>
            </div>
        </fieldset>
    );
}
