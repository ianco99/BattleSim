import type { MouseEvent, ReactElement } from "react";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { TurnSlotView } from "../../protocol/generated/TurnSlotView";
import { useStore } from "../../services/useStore";
import { useRoom, type OpenRoom } from "./RoomContext";
import { TableModel } from "./TableModel";

export function InitiativeTracker(): ReactElement {
    const { toolStore, model }: OpenRoom = useRoom();
    const selectedCombatantIDs: readonly number[] = useStore(toolStore).selectedCombatantIDs;
    const hasOrder: boolean = model.table.turn_order.length > 0;

    function select(event: MouseEvent, combatantID: number): void {
        const isAddingToGroup: boolean = event.shiftKey || event.ctrlKey || event.metaKey;
        if (isAddingToGroup && model.isDungeonMaster)
            toolStore.toggleSelected(combatantID);
        else
            toolStore.inspect(combatantID);
    }

    function renderCombatant(combatant: CombatantView): ReactElement {
        const isActive: boolean = model.activeTurnOf(combatant.id) !== null;
        return (
            <button
                key={combatant.id}
                type="button"
                className={isActive ? "tracker-entry is-active" : "tracker-entry"}
                aria-pressed={selectedCombatantIDs.includes(combatant.id)}
                onClick={(event: MouseEvent): void => select(event, combatant.id)}
            >
                <span className="tracker-total">{combatant.initiative_total ?? "–"}</span>
                <span className="tracker-name">
                    {combatant.name}
                    {combatant.is_concealed && <span className="badge">hidden from players</span>}
                </span>
                <span className="tracker-health">
                    {combatant.life_state === "dead" ? "dead" : TableModel.describeHealth(combatant.health)}
                </span>
                <span className="tracker-owner hint">
                    {TableModel.sideName(combatant.side_id)} · {model.controllerName(combatant)}
                </span>
            </button>
        );
    }

    if (!hasOrder)
        return (
            <div className="tracker">
                {model.table.combatants.length === 0 && <p className="hint">Nobody is on the battlefield yet.</p>}
                {model.table.combatants.map(renderCombatant)}
            </div>
        );

    return (
        <div className="tracker">
            {model.table.turn_order.map((turnSlot: TurnSlotView) => (
                <div
                    key={turnSlot.combatant_ids.join("-")}
                    className={turnSlot.combatant_ids.length > 1 ? "tracker-slot is-shared" : "tracker-slot"}
                >
                    {turnSlot.combatant_ids
                        .map((combatantID: number) => model.combatant(combatantID))
                        .filter((combatant: CombatantView | null) => combatant !== null)
                        .map(renderCombatant)}
                </div>
            ))}
        </div>
    );
}
