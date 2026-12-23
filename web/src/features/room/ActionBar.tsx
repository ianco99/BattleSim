import type { ReactElement } from "react";
import type { ActionOption } from "../../protocol/generated/ActionOption";
import type { AreaMovement } from "../../protocol/generated/AreaMovement";
import type { AreaView } from "../../protocol/generated/AreaView";
import type { AttackSheet } from "../../protocol/generated/AttackSheet";
import type { CombatantSheet } from "../../protocol/generated/CombatantSheet";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { ConditionView } from "../../protocol/generated/ConditionView";
import type { SpecialActionSheet } from "../../protocol/generated/SpecialActionSheet";
import type { TurnView } from "../../protocol/generated/TurnView";
import { useStore } from "../../services/useStore";
import { AreaMoveButtons } from "./AreaMoveButtons";
import { BasicActionButtons } from "./BasicActionButtons";
import { useRoom, type OpenRoom } from "./RoomContext";
import { SpellMenu } from "./SpellMenu";
import type { TableToolState } from "./TableToolStore";
import { ToolStatus } from "./ToolStatus";

export function ActionBar(): ReactElement | null {
    const { toolStore, model }: OpenRoom = useRoom();
    const { tool, selectedCombatantID }: TableToolState = useStore(toolStore);
    const actor: CombatantView | null = model.findActor(selectedCombatantID);
    const turn: TurnView | null = actor === null ? null : model.activeTurnOf(actor.id);
    const sheet: CombatantSheet | null = actor === null ? null : model.sheet(actor.id);

    if (!model.isInProgress())
        return null;
    if (actor === null || turn === null || sheet === null)
        return (
            <section className="action-bar" aria-label="Actions">
                <h3>{model.describeActiveTurn()}</h3>
                {model.isDungeonMaster && (
                    <div className="button-row">
                        {model.table.active_turns.map((activeTurn: TurnView) => (
                            <button
                                key={activeTurn.combatant_id}
                                type="button"
                                className="quiet small"
                                onClick={(): void => toolStore.select(activeTurn.combatant_id)}
                            >
                                Act for {model.nameOf(activeTurn.combatant_id)}
                            </button>
                        ))}
                    </div>
                )}
                {(tool.kind === "move" || tool.kind === "aim") && <ToolStatus />}
            </section>
        );

    const attacker: CombatantView = actor;
    const isMoving: boolean = tool.kind === "move" && tool.combatantID === attacker.id;

    function isExpended(isMatching: (option: ActionOption) => boolean): boolean {
        return attacker.private?.expended_options.some(isMatching) ?? false;
    }

    function aimAttack(attack: AttackSheet): void {
        toolStore.startAiming({
            combatantID: attacker.id,
            name: attack.name,
            action: { kind: "attack", attackIndex: attack.attack_index },
            targeting: {
                creatures: { count: 1, can_repeat_targets: false, is_sight_required: false, creature_type: null },
            },
            normalRangeInFeet: attack.normal_distance_in_feet,
            longestRangeInFeet: attack.longest_distance_in_feet,
            maximumCount: 1,
        });
    }

    function useSpecialAction(specialAction: SpecialActionSheet): void {
        if (specialAction.targeting === "self") {
            void toolStore.submit({
                use_special_action: {
                    combatant_id: attacker.id,
                    special_action_index: specialAction.special_action_index,
                    aim: "oneself",
                },
            });
            return;
        }
        toolStore.startAiming({
            combatantID: attacker.id,
            name: specialAction.name,
            action: { kind: "special_action", specialActionIndex: specialAction.special_action_index },
            targeting: specialAction.targeting,
            normalRangeInFeet: specialAction.range_in_feet,
            longestRangeInFeet: specialAction.range_in_feet,
            maximumCount: "creatures" in specialAction.targeting ? specialAction.targeting.creatures.count : 1,
        });
    }

    function aimArea(area: AreaView, movement: AreaMovement): void {
        toolStore.startAiming({
            combatantID: attacker.id,
            name: `Move ${area.name} (up to ${movement.distance_in_feet} ft)`,
            action: { kind: "move_area", areaID: area.id },
            targeting: { area: { shape: area.shape, is_sparing_allies: false } },
            normalRangeInFeet: 0,
            longestRangeInFeet: 0,
            maximumCount: 1,
        });
    }

    return (
        <section className="action-bar" aria-label="Actions">
            <div className="action-bar-title">
                <h3>{attacker.name}'s turn</h3>
                <span className="hint">
                    {turn.has_used_action ? "action used" : "action ready"} ·{" "}
                    {turn.has_used_bonus_action ? "bonus action used" : "bonus action ready"} ·{" "}
                    {turn.remaining_movement_in_feet} ft left
                    {turn.has_used_action && turn.remaining_attacks !== "" && ` · still: ${turn.remaining_attacks}`}
                </span>
                <button
                    type="button"
                    className="end-turn"
                    onClick={(): void => void toolStore.submit({ end_turn: { combatant_id: attacker.id } })}
                >
                    End turn
                </button>
            </div>
            <ToolStatus />
            <div className="button-row">
                <button
                    type="button"
                    className={isMoving ? "small" : "quiet small"}
                    aria-pressed={isMoving}
                    disabled={turn.remaining_movement_in_feet === 0 || attacker.private?.speed_in_feet === 0}
                    title={attacker.private?.speed_in_feet === 0 ? "Speed is 0" : undefined}
                    onClick={(): void => toolStore.startMoving(attacker.id)}
                >
                    Move
                </button>
                {sheet.stat_block.attacks.map((attack: AttackSheet) => (
                    <button
                        key={attack.attack_index}
                        type="button"
                        className="attack small"
                        title={`${attack.range}, ${attack.effects}`}
                        disabled={isExpended(
                            (option: ActionOption) =>
                                "attack" in option && option.attack.attack_index === attack.attack_index,
                        )}
                        onClick={(): void => aimAttack(attack)}
                    >
                        {attack.name}
                    </button>
                ))}
                {sheet.stat_block.special_actions
                    .filter((specialAction: SpecialActionSheet) => specialAction.cost !== "legendary action")
                    .map((specialAction: SpecialActionSheet) => (
                        <button
                            key={specialAction.special_action_index}
                            type="button"
                            className="quiet small"
                            title={`${specialAction.cost}: ${specialAction.effects}`}
                            disabled={isExpended(
                                (option: ActionOption) =>
                                    "special_action" in option &&
                                    option.special_action.special_action_index === specialAction.special_action_index,
                            )}
                            onClick={(): void => useSpecialAction(specialAction)}
                        >
                            {specialAction.name}
                        </button>
                    ))}
            </div>
            {sheet.stat_block.spells.length > 0 && <SpellMenu combatant={attacker} sheet={sheet} />}
            <AreaMoveButtons combatantID={attacker.id} turn={turn} onMove={aimArea} />
            <BasicActionButtons combatant={attacker} sheet={sheet} />
            {attacker.conditions
                .filter((condition: ConditionView) => condition.binding_name !== null || condition.has_escape_check)
                .map((condition: ConditionView) => (
                    <div key={condition.description} className="button-row">
                        {condition.has_escape_check && (
                            <button
                                type="button"
                                className="quiet small"
                                onClick={(): void =>
                                    void toolStore.submit({
                                        break_free: { combatant_id: attacker.id, condition: condition.condition },
                                    })
                                }
                            >
                                Break free ({condition.description})
                            </button>
                        )}
                        {condition.binding_name !== null &&
                            sheet.stat_block.attacks.map((attack: AttackSheet) => (
                                <button
                                    key={attack.attack_index}
                                    type="button"
                                    className="quiet small"
                                    onClick={(): void =>
                                        void toolStore.submit({
                                            attack_binding: {
                                                attacker_id: attacker.id,
                                                bound_combatant_id: attacker.id,
                                                condition: condition.condition,
                                                attack_index: attack.attack_index,
                                            },
                                        })
                                    }
                                >
                                    {attack.name} against the {condition.binding_name}
                                </button>
                            ))}
                    </div>
                ))}
        </section>
    );
}
