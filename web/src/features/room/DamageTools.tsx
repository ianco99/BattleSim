import { useState, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { NumberInput } from "../../layout/NumberInput";
import { SelectInput } from "../../layout/SelectInput";
import type { DamageType } from "../../protocol/generated/DamageType";
import type { DungeonMasterCommand } from "../../protocol/generated/DungeonMasterCommand";
import { MonsterChoices } from "../homebrew/MonsterChoices";
import { useRoom, type OpenRoom } from "./RoomContext";

export interface DamageToolsProperties {
    combatantIDs: readonly number[];
}

export function DamageTools(properties: DamageToolsProperties): ReactElement {
    const { connection }: OpenRoom = useRoom();
    const [amount, setAmount]: [number, Dispatch<SetStateAction<number>>] = useState<number>(5);
    const [damageType, setDamageType]: [DamageType, Dispatch<SetStateAction<DamageType>>] =
        useState<DamageType>("bludgeoning");
    const halfAmount: number = Math.floor(amount / 2);

    function damage(dealtAmount: number): void {
        const commands: DungeonMasterCommand[] = [];
        for (const combatantID of properties.combatantIDs)
            commands.push({
                deal_damage: { combatant_id: combatantID, amount: dealtAmount, damage_type: damageType },
            });
        void connection.commandTogether(commands);
    }

    function heal(): void {
        const commands: DungeonMasterCommand[] = [];
        for (const combatantID of properties.combatantIDs)
            commands.push({ restore_hit_points: { combatant_id: combatantID, amount } });
        void connection.commandTogether(commands);
    }

    return (
        <div className="tool-line">
            <NumberInput label="Amount of hit points" value={amount} minimum={1} maximum={999} onChange={setAmount} />
            <SelectInput
                label="Damage type"
                value={damageType}
                options={MonsterChoices.damageTypes}
                onChange={setDamageType}
            />
            <button type="button" className="danger small" onClick={(): void => damage(amount)}>
                Damage
            </button>
            <button
                type="button"
                className="danger small"
                disabled={halfAmount === 0}
                title="Half of the amount, rounded down"
                onClick={(): void => damage(halfAmount)}
            >
                Half ({halfAmount})
            </button>
            <button type="button" className="quiet small" onClick={heal}>
                Heal
            </button>
        </div>
    );
}
