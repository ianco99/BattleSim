import type { ChangeEvent, ReactElement } from "react";
import { NumberField } from "../../layout/NumberField";
import { SelectField } from "../../layout/SelectField";
import { TextField } from "../../layout/TextField";
import type { ActionTargeting } from "../../protocol/generated/ActionTargeting";
import type { Effect } from "../../protocol/generated/Effect";
import type { ResourcePool } from "../../protocol/generated/ResourcePool";
import type { SpecialActionCost } from "../../protocol/generated/SpecialActionCost";
import type { SpecialActionDefinition } from "../../protocol/generated/SpecialActionDefinition";
import { ChoiceCheckbox } from "../characters/ChoiceCheckbox";
import { EffectListEditor } from "./EffectListEditor";
import type { HomebrewDraftStore } from "./HomebrewDraftStore";
import { TargetChoices, type TargetName } from "./TargetChoices";

export interface SpecialActionEditorProperties {
    specialAction: SpecialActionDefinition;
    actionIndex: number;
    resources: readonly ResourcePool[];
    draftStore: HomebrewDraftStore;
}

type PlainCost = Extract<SpecialActionCost, string>;
type CostName = PlainCost | "part_of_multiattack";

const costNames: readonly CostName[] = ["action", "bonus_action", "free", "legendary", "part_of_multiattack"];
const usualSize: number = 15;
const largestSize: number = 500;
const longestRange: number = 1000;
const mostTargets: number = 20;
const mostUses: number = 20;
const highestRoll: number = 6;

export function SpecialActionEditor(properties: SpecialActionEditorProperties): ReactElement {
    const { specialAction, actionIndex, draftStore }: SpecialActionEditorProperties = properties;
    const targeting: ActionTargeting = specialAction.targeting;
    const targetName: TargetName = TargetChoices.nameOf(targeting);
    const areaSize: number | null = TargetChoices.sizeOf(targeting);
    const isSparingAllies: boolean =
        typeof targeting === "object" && "area" in targeting && targeting.area.is_sparing_allies;
    const costName: CostName = typeof specialAction.cost === "string" ? specialAction.cost : "part_of_multiattack";
    const ownResource: ResourcePool | undefined = properties.resources.find(
        (resource: ResourcePool) => resource.name === specialAction.resource_cost?.resource,
    );

    function change(changes: Partial<SpecialActionDefinition>): void {
        draftStore.changeSpecialAction(actionIndex, { ...specialAction, ...changes });
    }

    function changeCost(chosenCost: CostName): void {
        if (chosenCost === "legendary") {
            draftStore.makeLegendary(actionIndex, 1);
            return;
        }
        const cost: SpecialActionCost =
            chosenCost === "part_of_multiattack"
                ? { part_of_multiattack: { replaced_attack_count: 1 } }
                : chosenCost;
        change({ cost, resource_cost: costName === "legendary" ? null : specialAction.resource_cost });
    }

    return (
        <fieldset className="homebrew-entry">
            <legend>{specialAction.name}</legend>
            <div className="field-row">
                <TextField
                    label="Name"
                    value={specialAction.name}
                    onChange={(name: string): void => change({ name })}
                />
                <SelectField label="Takes" value={costName} options={costNames} onChange={changeCost} />
                {costName === "legendary" ? (
                    <NumberField
                        label="Legendary actions spent"
                        value={specialAction.resource_cost?.amount ?? 1}
                        minimum={1}
                        maximum={mostUses}
                        onChange={(amount: number): void => draftStore.makeLegendary(actionIndex, amount)}
                    />
                ) : (
                    <>
                        <NumberField
                            label="Uses per day (0: no limit)"
                            value={ownResource?.maximum ?? 0}
                            minimum={0}
                            maximum={mostUses}
                            onChange={(uses: number): void => draftStore.limitSpecialAction(actionIndex, uses)}
                        />
                        <NumberField
                            label="Recharges on a d6 of (0: never)"
                            value={specialAction.recharge?.lowest_roll ?? 0}
                            minimum={0}
                            maximum={highestRoll}
                            onChange={(lowestRoll: number): void =>
                                change({ recharge: lowestRoll > 1 ? { lowest_roll: lowestRoll } : null })
                            }
                        />
                    </>
                )}
                <SelectField
                    label="Affects"
                    value={targetName}
                    options={TargetChoices.names}
                    onChange={(name: TargetName): void =>
                        change({
                            targeting: TargetChoices.create(name, areaSize ?? usualSize, isSparingAllies),
                            range_in_feet: TargetChoices.needsRange(name)
                                ? Math.max(specialAction.range_in_feet, usualSize)
                                : 0,
                        })
                    }
                />
                {areaSize !== null && (
                    <NumberField
                        label="Size in feet"
                        value={areaSize}
                        minimum={5}
                        maximum={largestSize}
                        onChange={(size: number): void =>
                            change({ targeting: TargetChoices.create(targetName, size, isSparingAllies) })
                        }
                    />
                )}
                {typeof targeting === "object" && "creatures" in targeting && targetName === "several creatures" && (
                    <NumberField
                        label="How many"
                        value={targeting.creatures.count}
                        minimum={2}
                        maximum={mostTargets}
                        onChange={(count: number): void =>
                            change({ targeting: { creatures: { ...targeting.creatures, count } } })
                        }
                    />
                )}
                {TargetChoices.needsRange(targetName) && (
                    <NumberField
                        label="Range in feet"
                        value={specialAction.range_in_feet}
                        minimum={0}
                        maximum={longestRange}
                        onChange={(range: number): void => change({ range_in_feet: range })}
                    />
                )}
            </div>
            {areaSize !== null && (
                <ChoiceCheckbox
                    isChosen={isSparingAllies}
                    onToggle={(): void =>
                        change({ targeting: TargetChoices.create(targetName, areaSize, !isSparingAllies) })
                    }
                >
                    It spares its allies
                </ChoiceCheckbox>
            )}
            <span className="hint">What happens:</span>
            <EffectListEditor
                effects={specialAction.effects}
                canRequireSavingThrow={true}
                onChange={(effects: Effect[]): void => change({ effects })}
            />
            <label className="field">
                <span>What the DM does by hand</span>
                <textarea
                    rows={2}
                    value={specialAction.manual_effect ?? ""}
                    onChange={(event: ChangeEvent<HTMLTextAreaElement>): void =>
                        change({ manual_effect: event.target.value === "" ? null : event.target.value })
                    }
                />
            </label>
            <div className="button-row">
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void => draftStore.removeSpecialAction(actionIndex)}
                >
                    Remove this action
                </button>
            </div>
        </fieldset>
    );
}
