import type { ReactElement } from "react";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { RemainingResource } from "../../protocol/generated/RemainingResource";
import type { SpecialActionSheet } from "../../protocol/generated/SpecialActionSheet";
import { useRoom, type OpenRoom } from "./RoomContext";

export function LegendaryActionButtons(): ReactElement | null {
    const { toolStore, model }: OpenRoom = useRoom();
    const legendaryCombatants: CombatantView[] = model.legendaryCombatants();
    if (!model.isInProgress() || legendaryCombatants.length === 0)
        return null;

    function remainingUses(combatant: CombatantView, specialAction: SpecialActionSheet): number {
        const resource: RemainingResource | undefined = combatant.private?.resources.find(
            (remainingResource: RemainingResource) => remainingResource.name === specialAction.resource,
        );
        return resource?.count ?? 0;
    }

    function describeUses(combatant: CombatantView): string {
        const resource: RemainingResource | undefined = combatant.private?.resources.find(
            (remainingResource: RemainingResource) =>
                remainingResource.name === model.legendaryActionsOf(combatant.id)[0]?.resource,
        );
        return resource === undefined ? "" : ` (${resource.count} of ${resource.maximum} left)`;
    }

    return (
        <section className="legendary-actions" aria-label="Legendary actions">
            {legendaryCombatants.map((combatant: CombatantView) => (
                <div key={combatant.id} className="button-row">
                    <span className="hint">
                        {combatant.name}, legendary{describeUses(combatant)}:
                    </span>
                    {model.legendaryActionsOf(combatant.id).map((specialAction: SpecialActionSheet) => (
                        <button
                            key={specialAction.special_action_index}
                            type="button"
                            className="quiet small"
                            title={specialAction.effects}
                            disabled={
                                specialAction.resource !== null &&
                                remainingUses(combatant, specialAction) < specialAction.resource_amount
                            }
                            onClick={(): void => toolStore.useSpecialAction(combatant.id, specialAction)}
                        >
                            {specialAction.name}
                            {specialAction.resource_amount > 1 && ` (${specialAction.resource_amount})`}
                        </button>
                    ))}
                </div>
            ))}
        </section>
    );
}
