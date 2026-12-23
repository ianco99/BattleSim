import type { ReactElement } from "react";
import { EditableValue } from "../../layout/EditableValue";
import type { CombatantAdjustment } from "../../protocol/generated/CombatantAdjustment";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { TurnView } from "../../protocol/generated/TurnView";
import { useRoom, type OpenRoom } from "./RoomContext";
import { WrittenNumber } from "./WrittenNumber";

export interface TurnToolsProperties {
    combatant: CombatantView;
    turn: TurnView;
}

export function TurnTools(properties: TurnToolsProperties): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const { combatant, turn }: TurnToolsProperties = properties;
    const canUseReaction: boolean = combatant.private?.has_used_reaction === false;

    function adjust(adjustment: CombatantAdjustment): void {
        void connection.command({ adjust_combatant: { combatant_id: combatant.id, adjustment } });
    }

    function changeMovement(text: string): void {
        const writtenNumber: WrittenNumber | null = WrittenNumber.read(text);
        if (writtenNumber !== null)
            adjust({
                movement: { remaining_in_feet: writtenNumber.appliedTo(turn.remaining_movement_in_feet) },
            });
    }

    const pendingAttacks: string =
        turn.has_used_action && turn.remaining_attacks !== "" ? `still: ${turn.remaining_attacks}` : "";

    if (!model.isDungeonMaster)
        return (
            <span className="hint">
                {turn.has_used_action ? "action used" : "action ready"} ·{" "}
                {turn.has_used_bonus_action ? "bonus action used" : "bonus action ready"} ·{" "}
                {turn.remaining_movement_in_feet} ft left {pendingAttacks !== "" && `· ${pendingAttacks}`}
            </span>
        );

    return (
        <span className="turn-tools">
            <UseToggle
                label="Action"
                isAvailable={!turn.has_used_action}
                onChange={(isAvailable: boolean): void => adjust({ action: { is_available: isAvailable } })}
            />
            <UseToggle
                label="Bonus action"
                isAvailable={!turn.has_used_bonus_action}
                onChange={(isAvailable: boolean): void => adjust({ bonus_action: { is_available: isAvailable } })}
            />
            <UseToggle
                label="Reaction"
                isAvailable={canUseReaction}
                onChange={(isAvailable: boolean): void => adjust({ reaction: { is_available: isAvailable } })}
            />
            <span className="inline-field">
                <EditableValue
                    label="Movement left in feet"
                    value={String(turn.remaining_movement_in_feet)}
                    onCommit={changeMovement}
                />
                ft left
            </span>
            {pendingAttacks !== "" && <span className="hint">{pendingAttacks}</span>}
        </span>
    );
}

interface UseToggleProperties {
    label: string;
    isAvailable: boolean;
    onChange: (isAvailable: boolean) => void;
}

function UseToggle(properties: UseToggleProperties): ReactElement {
    return (
        <button
            type="button"
            className={properties.isAvailable ? "use-toggle is-available" : "use-toggle"}
            aria-pressed={properties.isAvailable}
            title={properties.isAvailable ? "Mark as used" : "Give it back"}
            onClick={(): void => properties.onChange(!properties.isAvailable)}
        >
            {properties.label}
        </button>
    );
}
