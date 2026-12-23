import type { Condition } from "../../protocol/generated/Condition";

type PlainCondition = Extract<Condition, string>;

export class ConditionChoices {
    private static readonly plainConditions: readonly PlainCondition[] = [
        "blinded",
        "deafened",
        "incapacitated",
        "invisible",
        "paralyzed",
        "petrified",
        "poisoned",
        "prone",
        "restrained",
        "stunned",
        "unconscious",
    ];
    private static readonly conditionsWithSource: readonly string[] = ["charmed", "frightened", "grappled"];

    public static readonly names: readonly string[] = [
        ...ConditionChoices.plainConditions,
        ...ConditionChoices.conditionsWithSource,
    ].sort();

    public static needsSource(name: string): boolean {
        return ConditionChoices.conditionsWithSource.includes(name);
    }

    public static nameOf(condition: Condition): string {
        return typeof condition === "string" ? condition : (Object.keys(condition)[0] ?? "");
    }

    public static create(name: string, sourceID: number | null): Condition | null {
        const plainCondition: PlainCondition | undefined = ConditionChoices.plainConditions.find(
            (candidate: PlainCondition) => candidate === name,
        );
        if (plainCondition !== undefined)
            return plainCondition;
        if (sourceID === null)
            return null;
        if (name === "charmed")
            return { charmed: { charmer_id: sourceID } };
        if (name === "frightened")
            return { frightened: { source_id: sourceID } };
        return { grappled: { grappler_id: sourceID } };
    }
}
