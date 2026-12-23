import type { ConditionDuration } from "../../protocol/generated/ConditionDuration";
import type { ConditionKind } from "../../protocol/generated/ConditionKind";
import type { DamageType } from "../../protocol/generated/DamageType";
import type { Effect } from "../../protocol/generated/Effect";
import type { SavingThrow } from "../../protocol/generated/SavingThrow";
import { DiceText } from "./DiceText";

export type ImprovisedDuration = "until_end_of_next_turn" | "until_removed" | "until_saved";

export interface ImprovisedChoices {
    name: string;
    damageDice: string;
    damageType: DamageType;
    healingDice: string;
    condition: ConditionKind | "none";
    duration: ImprovisedDuration;
    hasSavingThrow: boolean;
    savingThrow: SavingThrow;
    isHalvedOnSuccess: boolean;
}

export class ImprovisedEffect {
    public static readonly durations: readonly ImprovisedDuration[] = [
        "until_removed",
        "until_end_of_next_turn",
        "until_saved",
    ];
    public static readonly initialChoices: ImprovisedChoices = {
        name: "",
        damageDice: "2d6",
        damageType: "bludgeoning",
        healingDice: "",
        condition: "none",
        duration: "until_removed",
        hasSavingThrow: true,
        savingThrow: { ability: "dexterity", difficulty_class: 13 },
        isHalvedOnSuccess: true,
    };
    private static readonly usualName: string = "Something";
    private static readonly mostTurnsOfSaving: number = 10;

    private readonly choices: ImprovisedChoices;

    public constructor(choices: ImprovisedChoices) {
        this.choices = choices;
    }

    public name(): string {
        const name: string = this.choices.name.trim();
        return name === "" ? ImprovisedEffect.usualName : name;
    }

    public isUsable(): boolean {
        const areDiceReadable: boolean =
            ImprovisedEffect.isEmptyOrDice(this.choices.damageDice) &&
            ImprovisedEffect.isEmptyOrDice(this.choices.healingDice);
        return areDiceReadable && this.effects().length > 0;
    }

    public effects(): Effect[] {
        const harmfulEffects: Effect[] = [];
        if (this.choices.damageDice.trim() !== "")
            harmfulEffects.push({
                damage: { dice: DiceText.compact(this.choices.damageDice), damage_type: this.choices.damageType },
            });
        if (this.choices.condition !== "none")
            harmfulEffects.push({
                apply_condition: { condition: this.choices.condition, duration: this.conditionDuration() },
            });

        const effects: Effect[] = [];
        if (this.choices.hasSavingThrow && harmfulEffects.length > 0)
            effects.push({
                require_saving_throw: {
                    saving_throw: this.choices.savingThrow,
                    failure_effects: harmfulEffects,
                    is_damage_halved_on_success: this.choices.isHalvedOnSuccess,
                },
            });
        else
            effects.push(...harmfulEffects);
        if (this.choices.healingDice.trim() !== "")
            effects.push({ heal: { dice: DiceText.compact(this.choices.healingDice) } });
        return effects;
    }

    private conditionDuration(): ConditionDuration {
        if (this.choices.duration !== "until_saved")
            return this.choices.duration;
        return {
            until_saved: {
                saving_throw: this.choices.savingThrow,
                maximum_turns: ImprovisedEffect.mostTurnsOfSaving,
            },
        };
    }

    private static isEmptyOrDice(text: string): boolean {
        return text.trim() === "" || DiceText.isUsable(text);
    }
}
