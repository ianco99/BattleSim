import type { ConditionDuration } from "../../protocol/generated/ConditionDuration";
import type { SavingThrow } from "../../protocol/generated/SavingThrow";

export type DurationName =
    | "until removed"
    | "until the end of its next turn"
    | "until it saves"
    | "while grappled"
    | "special";

export class DurationChoices {
    private static readonly turnsInOneMinute: number = 10;
    private static readonly commonNames: readonly DurationName[] = [
        "until removed",
        "until the end of its next turn",
        "until it saves",
        "while grappled",
    ];

    public static namesWith(currentName: DurationName): readonly DurationName[] {
        if (DurationChoices.commonNames.includes(currentName))
            return DurationChoices.commonNames;
        return [...DurationChoices.commonNames, currentName];
    }

    public static nameOf(duration: ConditionDuration): DurationName {
        if (duration === "until_removed")
            return "until removed";
        if (duration === "until_end_of_next_turn")
            return "until the end of its next turn";
        if (duration === "until_grapple_ends")
            return "while grappled";
        if (duration === "until_end_of_current_turn")
            return "special";
        if ("until_saved" in duration)
            return "until it saves";
        return "special";
    }

    public static create(name: DurationName, currentDuration: ConditionDuration): ConditionDuration {
        if (name === "until removed")
            return "until_removed";
        if (name === "until the end of its next turn")
            return "until_end_of_next_turn";
        if (name === "while grappled")
            return "until_grapple_ends";
        if (name === "until it saves")
            return DurationChoices.untilSaved({ ability: "constitution", difficulty_class: 12 });
        return currentDuration;
    }

    public static untilSaved(savingThrow: SavingThrow): ConditionDuration {
        return { until_saved: { saving_throw: savingThrow, maximum_turns: DurationChoices.turnsInOneMinute } };
    }
}
