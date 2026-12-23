import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { SettingCheckbox } from "../../layout/SettingCheckbox";
import { DiceText } from "./DiceText";
import { useRoom, type OpenRoom } from "./RoomContext";

const quickDice: readonly string[] = ["d20", "d4", "d6", "d8", "d10", "d12", "d100"];
const longestLabelLength: number = 60;

export function DiceRoller(): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const [diceText, setDiceText]: [string, Dispatch<SetStateAction<string>>] = useState<string>("1d20");
    const [label, setLabel]: [string, Dispatch<SetStateAction<string>>] = useState<string>("");
    const [isSecret, setIsSecret]: [boolean, Dispatch<SetStateAction<boolean>>] = useState<boolean>(false);

    function roll(text: string): void {
        void connection.request({
            roll_dice: { label: label.trim(), dice: DiceText.compact(text), is_secret: isSecret },
        });
    }

    return (
        <form
            className="dice-roller"
            onSubmit={(event: React.FormEvent): void => {
                event.preventDefault();
                roll(diceText);
            }}
        >
            <div className="button-row">
                {quickDice.map((dice: string) => (
                    <button key={dice} type="button" className="quiet small" onClick={(): void => roll(dice)}>
                        {dice}
                    </button>
                ))}
            </div>
            <div className="tool-line">
                <input
                    aria-label="Dice to roll"
                    placeholder="2d6+3"
                    value={diceText}
                    onChange={(event: ChangeEvent<HTMLInputElement>): void => setDiceText(event.target.value)}
                />
                <input
                    aria-label="What for"
                    placeholder="What for (optional)"
                    maxLength={longestLabelLength}
                    value={label}
                    onChange={(event: ChangeEvent<HTMLInputElement>): void => setLabel(event.target.value)}
                />
                <button type="submit" className="small" disabled={!DiceText.isUsable(diceText)}>
                    Roll
                </button>
            </div>
            {model.isDungeonMaster && (
                <SettingCheckbox label="Only I see the result" isChecked={isSecret} onChange={setIsSecret} />
            )}
        </form>
    );
}
