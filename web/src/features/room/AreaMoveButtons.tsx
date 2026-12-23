import type { ReactElement } from "react";
import type { AreaMovement } from "../../protocol/generated/AreaMovement";
import type { AreaView } from "../../protocol/generated/AreaView";
import type { TurnView } from "../../protocol/generated/TurnView";
import { ActionPrice } from "./ActionPrice";
import { useRoom, type OpenRoom } from "./RoomContext";

export interface AreaMoveButtonsProperties {
    combatantID: number;
    turn: TurnView | null;
    onMove: (area: AreaView, movement: AreaMovement) => void;
}

export function AreaMoveButtons(properties: AreaMoveButtonsProperties): ReactElement | null {
    const { model }: OpenRoom = useRoom();
    const movableAreas: AreaView[] = model.movableAreasOf(properties.combatantID);
    if (movableAreas.length === 0)
        return null;

    function canMove(area: AreaView, movement: AreaMovement): boolean {
        if (properties.turn === null)
            return true;
        return !area.has_moved_this_turn && new ActionPrice(movement.cost).canBePaidIn(properties.turn);
    }

    return (
        <div className="button-row">
            {movableAreas.map((area: AreaView) => {
                const movement: AreaMovement | null = area.movement;
                if (movement === null)
                    return null;
                return (
                    <button
                        key={area.id}
                        type="button"
                        className="quiet small"
                        disabled={!canMove(area, movement)}
                        onClick={(): void => properties.onMove(area, movement)}
                    >
                        Move {area.name} ({new ActionPrice(movement.cost).description})
                    </button>
                );
            })}
        </div>
    );
}
