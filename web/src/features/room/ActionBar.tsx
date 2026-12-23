import type { ReactElement } from "react";
import type { ActionOption } from "../../protocol/generated/ActionOption";
import type { AreaMovement } from "../../protocol/generated/AreaMovement";
import type { AreaView } from "../../protocol/generated/AreaView";
import type { AttackSheet } from "../../protocol/generated/AttackSheet";
import type { CombatantSheet } from "../../protocol/generated/CombatantSheet";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { SpecialActionSheet } from "../../protocol/generated/SpecialActionSheet";
import type { TurnView } from "../../protocol/generated/TurnView";
import { useStore } from "../../services/useStore";
import { AreaMoveButtons } from "./AreaMoveButtons";
import { BasicActionButtons } from "./BasicActionButtons";
import { BindingButtons } from "./BindingButtons";
import { useRoom, type OpenRoom } from "./RoomContext";
import { SpellMenu } from "./SpellMenu";
import { SpellRepeatButtons } from "./SpellRepeatButtons";
import type { TableToolState } from "./TableToolStore";
import { ToolStatus } from "./ToolStatus";
import { TurnTools } from "./TurnTools";

export function ActionBar(): ReactElement | null {
    const { toolStore, model }: OpenRoom = useRoom();
    const { tool, selectedCombatantID, isIgnoringLimits }: TableToolState = useStore(toolStore);
    const actor: CombatantView | null = model.findActor(selectedCombatantID, isIgnoringLimits);
    const turn: TurnView | null = actor === null ? null : model.activeTurnOf(actor.id);
    const sheet: CombatantSheet | null = actor === null ? null : model.sheet(actor.id);

    if (!model.isInProgress() && !isIgnoringLimits)
        return null;
    if (actor === null || sheet === null || (turn === null && !isIgnoringLimits))
        return (
            <section className="action-bar" aria-label="Actions">
                <h3>{model.isInProgress() ? model.describeActiveTurn() : "Acting without limits"}</h3>
                {isIgnoringLimits && <p className="hint">Select any creature to act with it, whoever's turn it is.</p>}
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
    const canMove: boolean =
        isIgnoringLimits ||
        (turn !== null && turn.remaining_movement_in_feet > 0 && attacker.private?.speed_in_feet !== 0);
    const isMoving: boolean = tool.kind === "move" && tool.combatantID === attacker.id;

    function isExpended(isMatching: (option: ActionOption) => boolean): boolean {
        return !isIgnoringLimits && (attacker.private?.expended_options.some(isMatching) ?? false);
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
            maximumCount:
                typeof specialAction.targeting === "object" && "creatures" in specialAction.targeting
                    ? specialAction.targeting.creatures.count
                    : 1,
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
                <h3>{turn === null ? attacker.name : `${attacker.name}'s turn`}</h3>
                {isIgnoringLimits && <span className="badge is-free">no limits</span>}
                {turn !== null && <TurnTools combatant={attacker} turn={turn} />}
                {turn !== null && (
                    <button
                        type="button"
                        className="end-turn"
                        onClick={(): void => void toolStore.submit({ end_turn: { combatant_id: attacker.id } })}
                    >
                        End turn
                    </button>
                )}
            </div>
            <ToolStatus />
            <div className="button-row">
                <button
                    type="button"
                    className={isMoving ? "small" : "quiet small"}
                    aria-pressed={isMoving}
                    disabled={!canMove}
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
                                typeof option === "object" &&
                                "attack" in option &&
                                option.attack.attack_index === attack.attack_index,
                        )}
                        onClick={(): void => aimAttack(attack)}
                    >
                        {attack.name}
                    </button>
                ))}
                {sheet.stat_block.special_actions
                    .filter(
                        (specialAction: SpecialActionSheet) =>
                            isIgnoringLimits || specialAction.cost !== "legendary action",
                    )
                    .map((specialAction: SpecialActionSheet) => (
                        <button
                            key={specialAction.special_action_index}
                            type="button"
                            className="quiet small"
                            title={`${specialAction.cost}: ${specialAction.effects}`}
                            disabled={isExpended(
                                (option: ActionOption) =>
                                    typeof option === "object" &&
                                    "special_action" in option &&
                                    option.special_action.special_action_index === specialAction.special_action_index,
                            )}
                            onClick={(): void => useSpecialAction(specialAction)}
                        >
                            {specialAction.name}
                        </button>
                    ))}
            </div>
            <SpellRepeatButtons combatant={attacker} sheet={sheet} turn={isIgnoringLimits ? null : turn} />
            {sheet.stat_block.spells.length > 0 && <SpellMenu combatant={attacker} sheet={sheet} />}
            <AreaMoveButtons
                combatantID={attacker.id}
                turn={isIgnoringLimits ? null : turn}
                onMove={aimArea}
            />
            <BasicActionButtons combatant={attacker} sheet={sheet} />
            <BindingButtons combatant={attacker} attacks={sheet.stat_block.attacks} />
        </section>
    );
}
