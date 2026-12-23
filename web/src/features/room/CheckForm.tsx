import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { CheckChoices, type CheckChoice } from "./CheckChoices";
import { useRoom, type OpenRoom } from "./RoomContext";

export interface CheckFormProperties {
    combatantIDs: readonly number[];
}

export function CheckForm(properties: CheckFormProperties): ReactElement {
    const { connection, toolStore }: OpenRoom = useRoom();
    const [choiceID, setChoiceID]: [string, Dispatch<SetStateAction<string>>] =
        useState<string>("skill-perception");
    const [difficultyText, setDifficultyText]: [string, Dispatch<SetStateAction<string>>] = useState<string>("");

    async function roll(event: React.FormEvent): Promise<void> {
        event.preventDefault();
        const choice: CheckChoice | null = CheckChoices.find(choiceID);
        if (choice === null)
            return;
        const isAccepted: boolean = await connection.command({
            roll_checks: {
                combatant_ids: [...properties.combatantIDs],
                check: choice.check,
                difficulty_class: difficultyText === "" ? null : Number(difficultyText),
            },
        });
        if (isAccepted)
            toolStore.showPanel("log");
    }

    function renderGroup(label: string, choices: readonly CheckChoice[]): ReactElement {
        return (
            <optgroup label={label}>
                {choices.map((choice: CheckChoice) => (
                    <option key={choice.id} value={choice.id}>
                        {choice.label}
                    </option>
                ))}
            </optgroup>
        );
    }

    return (
        <form className="tool-line" onSubmit={(event: React.FormEvent): void => void roll(event)}>
            <select
                aria-label="Check"
                value={choiceID}
                onChange={(event: ChangeEvent<HTMLSelectElement>): void => setChoiceID(event.target.value)}
            >
                {renderGroup("Saving throws", CheckChoices.savingThrows)}
                {renderGroup("Skills", CheckChoices.skillChecks)}
                {renderGroup("Abilities", CheckChoices.abilityChecks)}
            </select>
            <input
                type="number"
                min={1}
                max={40}
                placeholder="DC (optional)"
                aria-label="Difficulty class"
                value={difficultyText}
                onChange={(event: ChangeEvent<HTMLInputElement>): void => setDifficultyText(event.target.value)}
            />
            <button type="submit" className="quiet small">
                Roll
            </button>
        </form>
    );
}
