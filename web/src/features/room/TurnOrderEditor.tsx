import type { ReactElement } from "react";
import type { TurnSlotView } from "../../protocol/generated/TurnSlotView";
import { useRoom, type OpenRoom } from "./RoomContext";
import { TurnOrderDraft } from "./TurnOrderDraft";

export function TurnOrderEditor(): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const draft: TurnOrderDraft = new TurnOrderDraft(
        model.table.turn_order.map((turnSlot: TurnSlotView) => turnSlot.combatant_ids),
    );

    function apply(changedDraft: TurnOrderDraft): void {
        void connection.request({
            command_battle: { command: { set_turn_order: { turn_order: changedDraft.toTurnSlots() } } },
        });
    }

    return (
        <ol className="turn-order-editor">
            {draft.slots.map((combatantIDs: readonly number[], slotIndex: number) => (
                <li key={combatantIDs.join("-")}>
                    <span>{combatantIDs.map((combatantID: number) => model.nameOf(combatantID)).join(" + ")}</span>
                    <span className="button-row">
                        <button
                            type="button"
                            className="quiet small"
                            disabled={slotIndex === 0}
                            onClick={(): void => apply(draft.withSlotMovedUp(slotIndex))}
                        >
                            Up
                        </button>
                        <button
                            type="button"
                            className="quiet small"
                            disabled={slotIndex === draft.slots.length - 1}
                            onClick={(): void => apply(draft.withSlotMovedUp(slotIndex + 1))}
                        >
                            Down
                        </button>
                        {combatantIDs.length === 1 ? (
                            <button
                                type="button"
                                className="quiet small"
                                disabled={slotIndex === 0}
                                onClick={(): void => apply(draft.withSlotJoinedToPrevious(slotIndex))}
                            >
                                Same time as above
                            </button>
                        ) : (
                            <button
                                type="button"
                                className="quiet small"
                                onClick={(): void => apply(draft.withSlotSplit(slotIndex))}
                            >
                                Split
                            </button>
                        )}
                    </span>
                </li>
            ))}
        </ol>
    );
}
