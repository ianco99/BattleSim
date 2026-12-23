import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { SelectInput } from "../../layout/SelectInput";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { Condition } from "../../protocol/generated/Condition";
import type { ConditionView } from "../../protocol/generated/ConditionView";
import type { DungeonMasterCommand } from "../../protocol/generated/DungeonMasterCommand";
import { ConditionChoices } from "./ConditionChoices";
import { useRoom, type OpenRoom } from "./RoomContext";

export interface ConditionToolsProperties {
    combatantIDs: readonly number[];
}

export function ConditionTools(properties: ConditionToolsProperties): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const [conditionName, setConditionName]: [string, Dispatch<SetStateAction<string>>] = useState<string>("prone");
    const [sourceID, setSourceID]: [number | null, Dispatch<SetStateAction<number | null>>] = useState<number | null>(
        null,
    );
    const condition: Condition | null = ConditionChoices.create(conditionName, sourceID);
    const removalCommands: DungeonMasterCommand[] = findRemovals();

    function apply(chosenCondition: Condition): void {
        const commands: DungeonMasterCommand[] = [];
        for (const combatantID of properties.combatantIDs) {
            if (combatantID !== sourceID)
                commands.push({ apply_condition: { combatant_id: combatantID, condition: chosenCondition } });
        }
        void connection.commandTogether(commands);
    }

    function findRemovals(): DungeonMasterCommand[] {
        const commands: DungeonMasterCommand[] = [];
        for (const combatantID of properties.combatantIDs) {
            const activeCondition: ConditionView | undefined = model
                .combatant(combatantID)
                ?.conditions.find((view: ConditionView) => ConditionChoices.nameOf(view.condition) === conditionName);
            if (activeCondition !== undefined)
                commands.push({
                    remove_condition: { combatant_id: combatantID, condition: activeCondition.condition },
                });
        }
        return commands;
    }

    return (
        <div className="tool-line">
            <SelectInput
                label="Condition"
                value={conditionName}
                options={ConditionChoices.names}
                onChange={setConditionName}
            />
            {ConditionChoices.needsSource(conditionName) && (
                <select
                    aria-label="Caused by"
                    value={sourceID ?? ""}
                    onChange={(event: ChangeEvent<HTMLSelectElement>): void =>
                        setSourceID(event.target.value === "" ? null : Number(event.target.value))
                    }
                >
                    <option value="">caused by…</option>
                    {model.table.combatants.map((candidate: CombatantView) => (
                        <option key={candidate.id} value={candidate.id}>
                            {candidate.name}
                        </option>
                    ))}
                </select>
            )}
            <button
                type="button"
                className="quiet small"
                disabled={condition === null}
                onClick={(): void => {
                    if (condition !== null)
                        apply(condition);
                }}
            >
                Apply
            </button>
            <button
                type="button"
                className="quiet small"
                disabled={removalCommands.length === 0}
                onClick={(): void => void connection.commandTogether(removalCommands)}
            >
                End
            </button>
        </div>
    );
}
