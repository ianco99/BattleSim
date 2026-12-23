import type { ChangeEvent, ReactElement } from "react";
import { EditableValue } from "../../layout/EditableValue";
import { SelectField } from "../../layout/SelectField";
import type { CombatantAdjustment } from "../../protocol/generated/CombatantAdjustment";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { CreatureSize } from "../../protocol/generated/CreatureSize";
import { MonsterChoices } from "../homebrew/MonsterChoices";
import { LifeStateTools } from "./LifeStateTools";
import { useRoom, type OpenRoom } from "./RoomContext";
import { TableModel } from "./TableModel";
import { WrittenNumber } from "./WrittenNumber";

export interface StatisticToolsProperties {
    combatant: CombatantView;
}

const highestExhaustionLevel: number = 6;

export function StatisticTools(properties: StatisticToolsProperties): ReactElement {
    const { connection }: OpenRoom = useRoom();
    const combatant: CombatantView = properties.combatant;
    const armorClass: number = combatant.private?.armor_class ?? 0;
    const speedInFeet: number = combatant.private?.speed_in_feet ?? 0;

    function adjust(adjustment: CombatantAdjustment): void {
        void connection.command({ adjust_combatant: { combatant_id: combatant.id, adjustment } });
    }

    function changeArmorClass(text: string): void {
        const writtenNumber: WrittenNumber | null = WrittenNumber.read(text);
        if (writtenNumber !== null)
            adjust({ armor_class: { armor_class: writtenNumber.appliedTo(armorClass) } });
    }

    function changeSpeed(text: string): void {
        const writtenNumber: WrittenNumber | null = WrittenNumber.read(text);
        if (writtenNumber !== null)
            adjust({ speed: { in_feet: writtenNumber.appliedTo(speedInFeet) } });
    }

    return (
        <div className="field-row">
            <label className="field">
                <span>Name</span>
                <EditableValue
                    label="Name"
                    value={combatant.name}
                    className="is-wide"
                    onCommit={(name: string): void => adjust({ name: { name } })}
                />
            </label>
            <label className="field">
                <span>Armor class</span>
                <EditableValue
                    label="Armor class"
                    value={String(armorClass)}
                    className="is-wide"
                    onCommit={changeArmorClass}
                />
            </label>
            <label className="field">
                <span>Speed (ft)</span>
                <EditableValue
                    label="Speed in feet"
                    value={String(speedInFeet)}
                    className="is-wide"
                    onCommit={changeSpeed}
                />
            </label>
            <SelectField
                label="Size"
                value={combatant.size}
                options={MonsterChoices.sizes}
                onChange={(size: CreatureSize): void => adjust({ size: { size } })}
            />
            <label className="field">
                <span>Side</span>
                <select
                    value={combatant.side_id}
                    onChange={(event: ChangeEvent<HTMLSelectElement>): void =>
                        adjust({ side: { side_id: Number(event.target.value) } })
                    }
                >
                    {TableModel.usualSideIDs.map((sideID: number) => (
                        <option key={sideID} value={sideID}>
                            {TableModel.sideName(sideID)}
                        </option>
                    ))}
                </select>
            </label>
            <label className="field">
                <span>Exhaustion</span>
                <select
                    value={combatant.private?.exhaustion_level ?? 0}
                    onChange={(event: ChangeEvent<HTMLSelectElement>): void =>
                        void connection.command({
                            set_exhaustion_level: {
                                combatant_id: combatant.id,
                                exhaustion_level: Number(event.target.value),
                            },
                        })
                    }
                >
                    {Array.from({ length: highestExhaustionLevel + 1 }, (_: unknown, level: number) => (
                        <option key={level}>{level}</option>
                    ))}
                </select>
            </label>
            <LifeStateTools combatant={combatant} />
        </div>
    );
}
