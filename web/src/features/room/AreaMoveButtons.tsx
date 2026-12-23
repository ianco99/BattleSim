import type { ReactElement } from "react";
import type { AreaMovement } from "../../protocol/generated/AreaMovement";
import type { AreaView } from "../../protocol/generated/AreaView";
import type { TurnView } from "../../protocol/generated/TurnView";
import { useRoom, type OpenRoom } from "./RoomContext";

export interface AreaMoveButtonsProperties {
    combatantID: number;
    turn: TurnView;
    onMove: (area: AreaView, movement: AreaMovement) => void;
}

export function AreaMoveButtons(properties: AreaMoveButtonsProperties): ReactElement | null {
    const { model }: OpenRoom = useRoom();
    const movableAreas: AreaView[] = model.movableAreasOf(properties.combatantID);
    if (movableAreas.length === 0)
        return null;

    function isPaidFor(movement: AreaMovement): boolean {
        if (movement.cost === "action")
            return !properties.turn.has_used_action;
        return movement.cost === null || !properties.turn.has_used_bonus_action;
    }

    function describeCost(movement: AreaMovement): string {
        if (movement.cost === null)
            return "free";
        return movement.cost === "action" ? "action" : "bonus action";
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
                        disabled={area.has_moved_this_turn || !isPaidFor(movement)}
                        onClick={(): void => properties.onMove(area, movement)}
                    >
                        Move {area.name} ({describeCost(movement)})
                    </button>
                );
            })}
        </div>
    );
}
