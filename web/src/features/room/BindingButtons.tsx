import type { ReactElement } from "react";
import type { AttackSheet } from "../../protocol/generated/AttackSheet";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { ConditionView } from "../../protocol/generated/ConditionView";
import { useRoom, type OpenRoom } from "./RoomContext";

export interface BindingButtonsProperties {
    combatant: CombatantView;
    attacks: readonly AttackSheet[];
}

export function BindingButtons(properties: BindingButtonsProperties): ReactElement[] {
    const { toolStore }: OpenRoom = useRoom();
    const combatantID: number = properties.combatant.id;
    const bindingConditions: ConditionView[] = properties.combatant.conditions.filter(
        (condition: ConditionView) => condition.binding_name !== null || condition.has_escape_check,
    );

    return bindingConditions.map((condition: ConditionView) => (
        <div key={condition.description} className="button-row">
            {condition.has_escape_check && (
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void =>
                        void toolStore.submit({
                            break_free: { combatant_id: combatantID, condition: condition.condition },
                        })
                    }
                >
                    Break free ({condition.description})
                </button>
            )}
            {condition.binding_name !== null &&
                properties.attacks.map((attack: AttackSheet) => (
                    <button
                        key={attack.attack_index}
                        type="button"
                        className="quiet small"
                        onClick={(): void =>
                            void toolStore.submit({
                                attack_binding: {
                                    attacker_id: combatantID,
                                    bound_combatant_id: combatantID,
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
    ));
}
