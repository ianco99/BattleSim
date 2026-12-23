import type { ReactElement } from "react";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import { useRoom, type OpenRoom } from "./RoomContext";

export function ReadiedActionButtons(): ReactElement | null {
    const { connection, model }: OpenRoom = useRoom();
    const readiedCombatants: CombatantView[] = model.readiedCombatants();
    if (!model.isDungeonMaster || !model.isInProgress() || readiedCombatants.length === 0)
        return null;

    return (
        <section className="off-turn-actions" aria-label="Readied actions">
            {readiedCombatants.map((combatant: CombatantView) => (
                <div key={combatant.id} className="button-row">
                    <span className="hint">{combatant.name}, ready for when:</span>
                    <button
                        type="button"
                        className="quiet small"
                        title="It happened: the readied action can be taken now"
                        onClick={(): void =>
                            void connection.command({ trigger_readied_action: { combatant_id: combatant.id } })
                        }
                    >
                        {combatant.private?.readied_action?.trigger}
                    </button>
                </div>
            ))}
        </section>
    );
}
