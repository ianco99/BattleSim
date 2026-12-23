import type { Ability } from "../../protocol/generated/Ability";
import type { CheckKind } from "../../protocol/generated/CheckKind";
import type { Skill } from "../../protocol/generated/Skill";
import { MonsterChoices } from "../homebrew/MonsterChoices";

export interface CheckChoice {
    id: string;
    label: string;
    check: CheckKind;
}

export class CheckChoices {
    private static readonly skills: readonly Skill[] = [
        "acrobatics",
        "animal_handling",
        "arcana",
        "athletics",
        "deception",
        "history",
        "insight",
        "intimidation",
        "investigation",
        "medicine",
        "nature",
        "perception",
        "performance",
        "persuasion",
        "religion",
        "sleight_of_hand",
        "stealth",
        "survival",
    ];

    public static readonly savingThrows: readonly CheckChoice[] = MonsterChoices.abilities.map(
        (ability: Ability): CheckChoice => ({
            id: `save-${ability}`,
            label: `${ability} save`,
            check: { saving_throw: { ability } },
        }),
    );
    public static readonly skillChecks: readonly CheckChoice[] = CheckChoices.skills.map(
        (skill: Skill): CheckChoice => ({
            id: `skill-${skill}`,
            label: skill.replaceAll("_", " "),
            check: { skill: { skill } },
        }),
    );
    public static readonly abilityChecks: readonly CheckChoice[] = MonsterChoices.abilities.map(
        (ability: Ability): CheckChoice => ({
            id: `ability-${ability}`,
            label: `${ability} check`,
            check: { ability: { ability } },
        }),
    );

    public static find(id: string): CheckChoice | null {
        const choices: CheckChoice[] = [
            ...CheckChoices.savingThrows,
            ...CheckChoices.skillChecks,
            ...CheckChoices.abilityChecks,
        ];
        return choices.find((choice: CheckChoice) => choice.id === id) ?? null;
    }
}
