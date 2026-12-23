import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";
import type { ActionCost } from "../../protocol/generated/ActionCost";
import type { BasicAction } from "../../protocol/generated/BasicAction";
import type { AttackSheet } from "../../protocol/generated/AttackSheet";
import type { CombatantSheet } from "../../protocol/generated/CombatantSheet";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { ConditionView } from "../../protocol/generated/ConditionView";
import type { Intent } from "../../protocol/generated/Intent";
import type { Maneuver } from "../../protocol/generated/Maneuver";
import type { ReadiedResponse } from "../../protocol/generated/ReadiedResponse";
import { useRoom, type OpenRoom } from "./RoomContext";
import type { TableToolStore } from "./TableToolStore";

export interface BasicActionButtonsProperties {
    combatant: CombatantView;
    sheet: CombatantSheet;
}

export function BasicActionButtons(properties: BasicActionButtonsProperties): ReactElement {
    const { toolStore, model }: OpenRoom = useRoom();
    const [isReadying, setIsReadying]: [boolean, Dispatch<SetStateAction<boolean>>] = useState<boolean>(false);
    const combatantID: number = properties.combatant.id;
    const bonusActionOptions: readonly BasicAction[] = properties.combatant.private?.bonus_action_options ?? [];
    const isSomeoneDying: boolean = model.table.combatants.some(
        (combatant: CombatantView) => typeof combatant.life_state === "object",
    );
    const isProne: boolean = properties.combatant.conditions.some(
        (condition: ConditionView) => condition.condition === "prone",
    );
    const canCharge: boolean = properties.sheet.stat_block.traits.includes("Aggressive");

    function submit(intent: Intent): void {
        void toolStore.submit(intent);
    }

    function chooseHelpTarget(isBonusAction: boolean): void {
        toolStore.startAiming({
            combatantID,
            name: "Help",
            action: { kind: "help", isBonusAction },
            targeting: {
                creatures: { count: 1, can_repeat_targets: false, is_sight_required: false, creature_type: null },
            },
            normalRangeInFeet: 5,
            longestRangeInFeet: 5,
            maximumCount: 1,
        });
    }

    function chooseDyingTarget(): void {
        toolStore.startAiming({
            combatantID,
            name: "Stabilize",
            action: { kind: "stabilize" },
            targeting: {
                creatures: { count: 1, can_repeat_targets: false, is_sight_required: false, creature_type: null },
            },
            normalRangeInFeet: 5,
            longestRangeInFeet: 5,
            maximumCount: 1,
        });
    }

    function chooseManeuverTarget(name: string, maneuver: Maneuver): void {
        toolStore.startAiming({
            combatantID,
            name,
            action: { kind: "maneuver", maneuver },
            targeting: {
                creatures: { count: 1, can_repeat_targets: false, is_sight_required: false, creature_type: null },
            },
            normalRangeInFeet: 5,
            longestRangeInFeet: 5,
            maximumCount: 1,
        });
    }

    function chooseChargeTarget(): void {
        toolStore.startAiming({
            combatantID,
            name: "Aggressive",
            action: { kind: "aggressive_move" },
            targeting: {
                creatures: { count: 1, can_repeat_targets: false, is_sight_required: true, creature_type: null },
            },
            normalRangeInFeet: 0,
            longestRangeInFeet: 0,
            maximumCount: 1,
        });
    }

    function renderAction(
        name: string,
        basicAction: BasicAction,
        perform: (actionCost: ActionCost) => void,
    ): ReactElement[] {
        const buttons: ReactElement[] = [
            <button key={name} type="button" className="quiet small" onClick={(): void => perform("action")}>
                {name}
            </button>,
        ];
        if (bonusActionOptions.includes(basicAction))
            buttons.push(
                <button
                    key={`${name}-bonus`}
                    type="button"
                    className="quiet small"
                    onClick={(): void => perform("bonus_action")}
                >
                    {name} (bonus)
                </button>,
            );
        return buttons;
    }

    return (
        <>
            <div className="button-row">
                {renderAction("Dash", "dash", (actionCost: ActionCost): void =>
                    submit({ dash: { combatant_id: combatantID, action_cost: actionCost } }),
                )}
                {renderAction("Disengage", "disengage", (actionCost: ActionCost): void =>
                    submit({ disengage: { combatant_id: combatantID, action_cost: actionCost } }),
                )}
                {renderAction("Dodge", "dodge", (actionCost: ActionCost): void =>
                    submit({ dodge: { combatant_id: combatantID, action_cost: actionCost } }),
                )}
                {renderAction("Help", "help", (actionCost: ActionCost): void =>
                    chooseHelpTarget(actionCost === "bonus_action"),
                )}
                {renderAction("Hide", "hide", (actionCost: ActionCost): void =>
                    submit({ hide: { combatant_id: combatantID, action_cost: actionCost } }),
                )}
                {isSomeoneDying && (
                    <button
                        type="button"
                        className="quiet small"
                        title="Medicine check, DC 10"
                        onClick={chooseDyingTarget}
                    >
                        Stabilize
                    </button>
                )}
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void => chooseManeuverTarget("Grapple", "grapple")}
                >
                    Grapple
                </button>
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void => chooseManeuverTarget("Shove prone", "knock_prone")}
                >
                    Shove prone
                </button>
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void => chooseManeuverTarget("Shove away", "push_away")}
                >
                    Shove away
                </button>
                {model.combatantsHeldBy(combatantID).map((heldCombatant: CombatantView) => (
                    <button
                        key={`release-${heldCombatant.id}`}
                        type="button"
                        className="quiet small"
                        onClick={(): void =>
                            submit({ release_grapple: { combatant_id: combatantID, target_id: heldCombatant.id } })
                        }
                    >
                        Release {heldCombatant.name}
                    </button>
                ))}
                <button
                    type="button"
                    className="quiet small"
                    aria-expanded={isReadying}
                    onClick={(): void => setIsReadying(!isReadying)}
                >
                    Ready…
                </button>
                {canCharge && (
                    <button type="button" className="quiet small" onClick={chooseChargeTarget}>
                        Aggressive (bonus)
                    </button>
                )}
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void =>
                        submit(
                            isProne
                                ? { stand_up: { combatant_id: combatantID } }
                                : { drop_prone: { combatant_id: combatantID } },
                        )
                    }
                >
                    {isProne ? "Stand up" : "Drop prone"}
                </button>
                {properties.combatant.private?.concentration != null && (
                    <button
                        type="button"
                        className="quiet small"
                        onClick={(): void => submit({ end_concentration: { combatant_id: combatantID } })}
                    >
                        Stop concentrating
                    </button>
                )}
            </div>
            {isReadying && (
                <ReadyForm
                    combatantID={combatantID}
                    attacks={properties.sheet.stat_block.attacks}
                    toolStore={toolStore}
                    onFinished={(): void => setIsReadying(false)}
                />
            )}
        </>
    );
}

interface ReadyFormProperties {
    combatantID: number;
    attacks: readonly AttackSheet[];
    toolStore: TableToolStore;
    onFinished: () => void;
}

function ReadyForm(properties: ReadyFormProperties): ReactElement {
    const [trigger, setTrigger]: [string, Dispatch<SetStateAction<string>>] = useState<string>("");
    const [responseChoice, setResponseChoice]: [string, Dispatch<SetStateAction<string>>] = useState<string>("move");

    function ready(event: React.FormEvent): void {
        event.preventDefault();
        const response: ReadiedResponse =
            responseChoice === "move" ? "move" : { attack: { attack_index: Number(responseChoice) } };
        void properties.toolStore.submit({
            ready: { combatant_id: properties.combatantID, readied_action: { trigger: trigger.trim(), response } },
        });
        properties.onFinished();
    }

    return (
        <form className="tool-line" onSubmit={ready}>
            <input
                required={true}
                maxLength={160}
                placeholder="When… (the DM decides when it happens)"
                aria-label="Trigger"
                value={trigger}
                onChange={(event: ChangeEvent<HTMLInputElement>): void => setTrigger(event.target.value)}
            />
            <select
                aria-label="Response"
                value={responseChoice}
                onChange={(event: ChangeEvent<HTMLSelectElement>): void => setResponseChoice(event.target.value)}
            >
                <option value="move">move</option>
                {properties.attacks.map((attack: AttackSheet) => (
                    <option key={attack.attack_index} value={attack.attack_index}>
                        attack with {attack.name}
                    </option>
                ))}
            </select>
            <button type="submit" className="small">
                Ready
            </button>
        </form>
    );
}
