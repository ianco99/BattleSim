import type { ReactElement } from "react";
import type { Ability } from "../../protocol/generated/Ability";
import type { CharacterAllowances } from "../../protocol/generated/CharacterAllowances";
import type { CharacterChoices } from "../../protocol/generated/CharacterChoices";
import type { CharacterDraftStore } from "./CharacterDraftStore";

export interface AbilityScoreSectionProperties {
    choices: CharacterChoices;
    allowances: CharacterAllowances;
    draftStore: CharacterDraftStore;
}

const abilities: readonly Ability[] = [
    "strength",
    "dexterity",
    "constitution",
    "intelligence",
    "wisdom",
    "charisma",
];

const lowestScore: number = 3;
const highestScore: number = 18;

export function AbilityScoreSection(properties: AbilityScoreSectionProperties): ReactElement {
    const { choices, allowances, draftStore }: AbilityScoreSectionProperties = properties;
    const increaseByAbility: Map<Ability, number> = new Map<Ability, number>();
    let spentPoints: number = 0;
    for (const increase of choices.ability_score_increases) {
        increaseByAbility.set(increase.ability, increase.amount);
        spentPoints += increase.amount;
    }

    return (
        <section className="card">
            <h2>Ability scores</h2>
            <p className="hint">
                Type the scores you rolled or bought. Bonuses from the species are added on the sheet.
                {allowances.ability_score_points > 0 &&
                    ` Points to spend: ${spentPoints} of ${allowances.ability_score_points}.`}
            </p>
            <div className="ability-grid">
                {abilities.map((ability: Ability) => (
                    <div key={ability} className="ability-cell">
                        <label className="field">
                            <span className="capitalized">{ability}</span>
                            <input
                                type="number"
                                min={lowestScore}
                                max={highestScore}
                                value={choices.base_ability_scores[ability]}
                                onChange={(event): void =>
                                    draftStore.changeAbilityScore(ability, Math.max(0, event.target.valueAsNumber || 0))
                                }
                            />
                        </label>
                        {allowances.ability_score_points > 0 && (
                            <label className="increase">
                                <span>+</span>
                                <span className="visually-hidden">points for {ability}</span>
                                <input
                                    type="number"
                                    min={0}
                                    max={allowances.ability_score_points}
                                    value={increaseByAbility.get(ability) ?? 0}
                                    onChange={(event): void =>
                                        draftStore.changeAbilityScoreIncrease(
                                            ability,
                                            Math.max(0, event.target.valueAsNumber || 0),
                                        )
                                    }
                                />
                            </label>
                        )}
                    </div>
                ))}
            </div>
        </section>
    );
}
