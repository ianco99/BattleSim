import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { SelectInput } from "../../layout/SelectInput";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { ConditionKind } from "../../protocol/generated/ConditionKind";
import type { DamageType } from "../../protocol/generated/DamageType";
import type { SavingThrow } from "../../protocol/generated/SavingThrow";
import { MonsterChoices } from "../homebrew/MonsterChoices";
import { SavingThrowFields } from "../homebrew/SavingThrowFields";
import { ImprovisedEffect, type ImprovisedChoices, type ImprovisedDuration } from "./ImprovisedEffect";
import { useRoom, type OpenRoom } from "./RoomContext";

export interface ImproviseFormProperties {
    combatantIDs: readonly number[];
}

const conditionOptions: readonly (ConditionKind | "none")[] = ["none", ...MonsterChoices.conditions];
const longestNameLength: number = 60;

export function ImproviseForm(properties: ImproviseFormProperties): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const [choices, setChoices]: [ImprovisedChoices, Dispatch<SetStateAction<ImprovisedChoices>>] =
        useState<ImprovisedChoices>(ImprovisedEffect.initialChoices);
    const [sourceID, setSourceID]: [number | null, Dispatch<SetStateAction<number | null>>] = useState<number | null>(
        null,
    );
    const improvisedEffect: ImprovisedEffect = new ImprovisedEffect(choices);

    function change(changedChoices: Partial<ImprovisedChoices>): void {
        setChoices({ ...choices, ...changedChoices });
    }

    function apply(event: React.FormEvent): void {
        event.preventDefault();
        void connection.command({
            improvise_effect: {
                name: improvisedEffect.name(),
                source_id: sourceID,
                target_ids: [...properties.combatantIDs],
                effects: improvisedEffect.effects(),
            },
        });
    }

    return (
        <form className="improvise-form" onSubmit={apply}>
            <div className="tool-line">
                <input
                    maxLength={longestNameLength}
                    placeholder="What happens (rocks fall)"
                    aria-label="What happens"
                    value={choices.name}
                    onChange={(event: ChangeEvent<HTMLInputElement>): void => change({ name: event.target.value })}
                />
                <select
                    aria-label="Caused by"
                    value={sourceID ?? ""}
                    onChange={(event: ChangeEvent<HTMLSelectElement>): void =>
                        setSourceID(event.target.value === "" ? null : Number(event.target.value))
                    }
                >
                    <option value="">caused by nobody</option>
                    {model.table.combatants.map((candidate: CombatantView) => (
                        <option key={candidate.id} value={candidate.id}>
                            by {candidate.name}
                        </option>
                    ))}
                </select>
            </div>
            <div className="tool-line">
                <input
                    placeholder="Damage (6d6)"
                    aria-label="Damage dice"
                    value={choices.damageDice}
                    onChange={(event: ChangeEvent<HTMLInputElement>): void =>
                        change({ damageDice: event.target.value })
                    }
                />
                <SelectInput
                    label="Damage type"
                    value={choices.damageType}
                    options={MonsterChoices.damageTypes}
                    onChange={(damageType: DamageType): void => change({ damageType })}
                />
                <input
                    placeholder="Healing (2d4+2)"
                    aria-label="Healing dice"
                    value={choices.healingDice}
                    onChange={(event: ChangeEvent<HTMLInputElement>): void =>
                        change({ healingDice: event.target.value })
                    }
                />
            </div>
            <div className="tool-line">
                <SelectInput
                    label="Condition"
                    value={choices.condition}
                    options={conditionOptions}
                    onChange={(condition: ConditionKind | "none"): void => change({ condition })}
                />
                {choices.condition !== "none" && (
                    <SelectInput
                        label="How long"
                        value={choices.duration}
                        options={ImprovisedEffect.durations}
                        onChange={(duration: ImprovisedDuration): void => change({ duration })}
                    />
                )}
            </div>
            <label className="setting">
                <input
                    type="checkbox"
                    checked={choices.hasSavingThrow}
                    onChange={(event: ChangeEvent<HTMLInputElement>): void =>
                        change({ hasSavingThrow: event.target.checked })
                    }
                />
                A saving throw avoids it
            </label>
            {(choices.hasSavingThrow || choices.duration === "until_saved") && (
                <div className="tool-line">
                    <SavingThrowFields
                        savingThrow={choices.savingThrow}
                        onChange={(savingThrow: SavingThrow): void => change({ savingThrow })}
                    />
                </div>
            )}
            {choices.hasSavingThrow && (
                <label className="setting">
                    <input
                        type="checkbox"
                        checked={choices.isHalvedOnSuccess}
                        onChange={(event: ChangeEvent<HTMLInputElement>): void =>
                            change({ isHalvedOnSuccess: event.target.checked })
                        }
                    />
                    Half damage on a success
                </label>
            )}
            <button type="submit" className="small" disabled={!improvisedEffect.isUsable()}>
                Make it happen
            </button>
        </form>
    );
}
