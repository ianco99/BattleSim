import type { ReactElement } from "react";
import type { ActionOption } from "../../protocol/generated/ActionOption";
import type { CombatantAdjustment } from "../../protocol/generated/CombatantAdjustment";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { PrivateView } from "../../protocol/generated/PrivateView";
import type { RemainingResource } from "../../protocol/generated/RemainingResource";
import { PipRow } from "./PipRow";
import { useRoom, type OpenRoom } from "./RoomContext";

export interface ResourceToolsProperties {
    combatant: CombatantView;
}

interface SlotCount {
    level: number;
    count: number;
    maximum: number;
}

export function ResourceTools(properties: ResourceToolsProperties): ReactElement | null {
    const { connection, model }: OpenRoom = useRoom();
    const combatant: CombatantView = properties.combatant;
    const details: PrivateView | null = combatant.private;
    if (details === null)
        return null;

    function adjust(adjustment: CombatantAdjustment): void {
        void connection.command({ adjust_combatant: { combatant_id: combatant.id, adjustment } });
    }

    const slotCounts: SlotCount[] = [];
    details.maximum_spell_slots.forEach((maximum: number, slotIndex: number): void => {
        const count: number = details.spell_slots[slotIndex] ?? 0;
        if (maximum > 0 || count > 0)
            slotCounts.push({ level: slotIndex + 1, count, maximum });
    });

    return (
        <div className="resource-tools">
            {slotCounts.map((slotCount: SlotCount) => (
                <PipRow
                    key={slotCount.level}
                    label={`Level ${slotCount.level} slots`}
                    count={slotCount.count}
                    maximum={slotCount.maximum}
                    onChange={
                        model.isDungeonMaster
                            ? (count: number): void =>
                                  adjust({ spell_slots: { slot_level: slotCount.level, count } })
                            : null
                    }
                />
            ))}
            {details.resources.map((resource: RemainingResource) => (
                <PipRow
                    key={resource.name}
                    label={resource.name}
                    count={resource.count}
                    maximum={resource.maximum}
                    onChange={
                        model.isDungeonMaster
                            ? (count: number): void => adjust({ resource: { resource: resource.name, count } })
                            : null
                    }
                />
            ))}
            {details.expended_options.map((option: ActionOption) => (
                <div key={JSON.stringify(option)} className="pip-row">
                    <span>
                        {model.describeOption(combatant.id, option)} <span className="hint">used</span>
                    </span>
                    {model.isDungeonMaster && (
                        <button
                            type="button"
                            className="quiet small"
                            onClick={(): void =>
                                adjust({ action_option: { action_option: option, is_ready: true } })
                            }
                        >
                            Ready again
                        </button>
                    )}
                </div>
            ))}
        </div>
    );
}
