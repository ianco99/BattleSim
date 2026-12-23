import type { ReactElement } from "react";
import { useRoom, type OpenRoom } from "./RoomContext";
import { TableModel } from "./TableModel";

export function SelectionShortcuts(): ReactElement {
    const { toolStore, model }: OpenRoom = useRoom();
    const sideIDs: number[] = model.sideIDs();

    return (
        <div className="button-row">
            {sideIDs.map((sideID: number) => (
                <button
                    key={sideID}
                    type="button"
                    className="quiet small"
                    onClick={(): void => toolStore.selectTogether(model.combatantIDsOfSide(sideID))}
                >
                    {TableModel.sideName(sideID)}
                </button>
            ))}
            {sideIDs.length > 1 && (
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void => toolStore.selectTogether(model.combatantIDsOfSide(null))}
                >
                    Everyone
                </button>
            )}
        </div>
    );
}
