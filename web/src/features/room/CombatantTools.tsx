import type { ReactElement } from "react";
import type { ActiveEffectView } from "../../protocol/generated/ActiveEffectView";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { ConditionView } from "../../protocol/generated/ConditionView";
import { CheckForm } from "./CheckForm";
import { ConditionTools } from "./ConditionTools";
import { DamageTools } from "./DamageTools";
import { ImproviseForm } from "./ImproviseForm";
import { PresenceTools } from "./PresenceTools";
import { useRoom, type OpenRoom } from "./RoomContext";
import { StatisticTools } from "./StatisticTools";

export interface CombatantToolsProperties {
    combatant: CombatantView;
}

export function CombatantTools(properties: CombatantToolsProperties): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const combatant: CombatantView = properties.combatant;
    const combatantIDs: readonly number[] = [combatant.id];
    const isWaitingForTurn: boolean = model.isInProgress() && model.activeTurnOf(combatant.id) === null;

    return (
        <div className="combatant-tools">
            <DamageTools combatantIDs={combatantIDs} />
            <ConditionTools combatantIDs={combatantIDs} />
            <div className="button-row">
                {combatant.conditions.map((activeCondition: ConditionView) => (
                    <button
                        key={activeCondition.description}
                        type="button"
                        className="quiet small"
                        onClick={(): void =>
                            void connection.command({
                                remove_condition: {
                                    combatant_id: combatant.id,
                                    condition: activeCondition.condition,
                                },
                            })
                        }
                    >
                        End {activeCondition.description}
                    </button>
                ))}
                {combatant.active_effects.map((activeEffect: ActiveEffectView, effectIndex: number) => (
                    <button
                        key={effectIndex}
                        type="button"
                        className="quiet small"
                        onClick={(): void =>
                            void connection.command({
                                end_effect: { combatant_id: combatant.id, source: activeEffect.source },
                            })
                        }
                    >
                        End {activeEffect.name}
                    </button>
                ))}
                {combatant.is_hiding && (
                    <button
                        type="button"
                        className="quiet small"
                        onClick={(): void =>
                            void connection.command({ reveal_combatant: { combatant_id: combatant.id } })
                        }
                    >
                        Found by its enemies
                    </button>
                )}
                {combatant.private?.readied_action != null && (
                    <button
                        type="button"
                        className="small"
                        onClick={(): void =>
                            void connection.command({ trigger_readied_action: { combatant_id: combatant.id } })
                        }
                    >
                        Trigger: “{combatant.private.readied_action.trigger}”
                    </button>
                )}
                {isWaitingForTurn && (
                    <button
                        type="button"
                        className="quiet small"
                        onClick={(): void =>
                            void connection.command({ start_turn_of: { combatant_id: combatant.id } })
                        }
                    >
                        Start its turn now
                    </button>
                )}
            </div>
            <PresenceTools combatants={[combatant]} />
            <details>
                <summary>Name, numbers and state</summary>
                <StatisticTools combatant={combatant} />
            </details>
            <details>
                <summary>Roll a check or save</summary>
                <CheckForm combatantIDs={combatantIDs} />
            </details>
            <details>
                <summary>Improvise something</summary>
                <ImproviseForm combatantIDs={combatantIDs} />
            </details>
        </div>
    );
}
