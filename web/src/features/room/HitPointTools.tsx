import type { ReactElement } from "react";
import { EditableValue } from "../../layout/EditableValue";
import type { CombatantAdjustment } from "../../protocol/generated/CombatantAdjustment";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import { useRoom, type OpenRoom } from "./RoomContext";
import { WrittenNumber } from "./WrittenNumber";

export interface HitPointToolsProperties {
    combatant: CombatantView;
}

export function HitPointTools(properties: HitPointToolsProperties): ReactElement | null {
    const { connection }: OpenRoom = useRoom();
    const combatant: CombatantView = properties.combatant;
    if (typeof combatant.health !== "object")
        return null;
    const { current, maximum, temporary }: { current: number; maximum: number; temporary: number } =
        combatant.health.exact;

    function adjust(adjustment: CombatantAdjustment): void {
        void connection.command({ adjust_combatant: { combatant_id: combatant.id, adjustment } });
    }

    function changeHitPoints(text: string): void {
        const writtenNumber: WrittenNumber | null = WrittenNumber.read(text);
        if (writtenNumber === null)
            connection.showProblem("Write a number of hit points, such as -12, +8 or 30");
        else if (writtenNumber.isLoss)
            void connection.command({
                deal_damage: {
                    combatant_id: combatant.id,
                    amount: writtenNumber.amount,
                    damage_type: "bludgeoning",
                },
            });
        else if (writtenNumber.isGain)
            void connection.command({
                restore_hit_points: { combatant_id: combatant.id, amount: writtenNumber.amount },
            });
        else
            adjust({ hit_points: { current: writtenNumber.amount } });
    }

    function changeMaximum(text: string): void {
        const writtenNumber: WrittenNumber | null = WrittenNumber.read(text);
        if (writtenNumber !== null)
            adjust({ maximum_hit_points: { maximum: writtenNumber.appliedTo(maximum) } });
    }

    function changeTemporary(text: string): void {
        const writtenNumber: WrittenNumber | null = WrittenNumber.read(text);
        if (writtenNumber !== null)
            adjust({ temporary_hit_points: { amount: writtenNumber.appliedTo(temporary) } });
    }

    return (
        <div>
            <div className="hit-point-line">
                <EditableValue
                    label="Hit points: -12 is damage, +8 heals, 30 sets them"
                    value={String(current)}
                    className="is-large"
                    onCommit={changeHitPoints}
                />
                <span>of</span>
                <EditableValue label="Maximum hit points" value={String(maximum)} onCommit={changeMaximum} />
                <span>HP, temporary</span>
                <EditableValue label="Temporary hit points" value={String(temporary)} onCommit={changeTemporary} />
            </div>
            <p className="hint">Type -12 for damage, +8 to heal, or 30 to set them.</p>
        </div>
    );
}
