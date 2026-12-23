import type { ReactElement } from "react";
import type { AwayCombatantView } from "../../protocol/generated/AwayCombatantView";
import { useRoom, type OpenRoom } from "./RoomContext";
import { TableModel } from "./TableModel";

export function AwayList(): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const awayCombatants: readonly AwayCombatantView[] = model.table.away_combatants;

    function bringBack(combatantIDs: number[]): void {
        void connection.request({ bring_back_combatants: { combatant_ids: combatantIDs, position: null } });
    }

    return (
        <section>
            <h3>Away</h3>
            <ul className="member-list">
                {awayCombatants.map((combatant: AwayCombatantView) => (
                    <li key={combatant.id}>
                        <span>{combatant.name}</span>
                        <span className="hint">
                            {TableModel.sideName(combatant.side_id)}
                            {combatant.scene_name !== null && ` · in ${combatant.scene_name}`}
                        </span>
                        <button
                            type="button"
                            className="quiet small"
                            onClick={(): void => bringBack([combatant.id])}
                        >
                            Bring here
                        </button>
                    </li>
                ))}
            </ul>
            {awayCombatants.length > 1 && (
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void =>
                        bringBack(awayCombatants.map((combatant: AwayCombatantView) => combatant.id))
                    }
                >
                    Bring everyone here
                </button>
            )}
        </section>
    );
}
