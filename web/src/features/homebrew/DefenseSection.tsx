import type { ReactElement } from "react";
import { SelectField } from "../../layout/SelectField";
import type { Ability } from "../../protocol/generated/Ability";
import type { ConditionKind } from "../../protocol/generated/ConditionKind";
import type { DamageType } from "../../protocol/generated/DamageType";
import type { MonsterDefinition } from "../../protocol/generated/MonsterDefinition";
import type { Skill } from "../../protocol/generated/Skill";
import type { SkillProficiency } from "../../protocol/generated/SkillProficiency";
import type { SkillSummary } from "../../protocol/generated/SkillSummary";
import { ChoiceCheckbox } from "../characters/ChoiceCheckbox";
import { DamageAffinityChoices, type AffinityName } from "./DamageAffinityChoices";
import type { HomebrewDraftStore } from "./HomebrewDraftStore";
import { MonsterChoices } from "./MonsterChoices";

export interface DefenseSectionProperties {
    definition: MonsterDefinition;
    skills: readonly SkillSummary[];
    draftStore: HomebrewDraftStore;
}

type SkillTraining = "untrained" | "proficient" | "expert";

const skillTrainings: readonly SkillTraining[] = ["untrained", "proficient", "expert"];

export function DefenseSection(properties: DefenseSectionProperties): ReactElement {
    const { definition, draftStore }: DefenseSectionProperties = properties;

    function toggleSavingThrow(ability: Ability): void {
        const abilities: Ability[] = definition.saving_throw_proficiencies.filter(
            (candidate: Ability) => candidate !== ability,
        );
        if (abilities.length === definition.saving_throw_proficiencies.length)
            abilities.push(ability);
        draftStore.changeDefinition({ saving_throw_proficiencies: abilities });
    }

    function toggleConditionImmunity(condition: ConditionKind): void {
        const conditions: ConditionKind[] = definition.condition_immunities.filter(
            (candidate: ConditionKind) => candidate !== condition,
        );
        if (conditions.length === definition.condition_immunities.length)
            conditions.push(condition);
        draftStore.changeDefinition({ condition_immunities: conditions });
    }

    function trainingIn(skill: Skill): SkillTraining {
        const proficiency: SkillProficiency | undefined = definition.skill_proficiencies.find(
            (candidate: SkillProficiency) => candidate.skill === skill,
        );
        if (proficiency === undefined)
            return "untrained";
        return proficiency.is_expert ? "expert" : "proficient";
    }

    function changeTraining(skill: Skill, training: SkillTraining): void {
        const proficiencies: SkillProficiency[] = definition.skill_proficiencies.filter(
            (candidate: SkillProficiency) => candidate.skill !== skill,
        );
        if (training !== "untrained")
            proficiencies.push({ skill, is_expert: training === "expert" });
        draftStore.changeDefinition({ skill_proficiencies: proficiencies });
    }

    return (
        <section className="card">
            <h2>Defenses and skills</h2>
            <h3>Saving throw proficiencies</h3>
            <div className="choice-grid">
                {MonsterChoices.abilities.map((ability: Ability) => (
                    <ChoiceCheckbox
                        key={ability}
                        isChosen={definition.saving_throw_proficiencies.includes(ability)}
                        onToggle={(): void => toggleSavingThrow(ability)}
                    >
                        <span className="capitalized">{ability}</span>
                    </ChoiceCheckbox>
                ))}
            </div>
            <details>
                <summary>Damage it resists, ignores or suffers more from</summary>
                <div className="field-row">
                    {MonsterChoices.damageTypes.map((damageType: DamageType) => (
                        <SelectField
                            key={damageType}
                            label={damageType}
                            value={DamageAffinityChoices.nameOf(definition.damage_affinities, damageType)}
                            options={DamageAffinityChoices.names}
                            onChange={(affinity: AffinityName): void =>
                                draftStore.changeDefinition({
                                    damage_affinities: DamageAffinityChoices.change(
                                        definition.damage_affinities,
                                        damageType,
                                        affinity,
                                    ),
                                })
                            }
                        />
                    ))}
                </div>
            </details>
            <details>
                <summary>Conditions it is immune to</summary>
                <div className="choice-grid">
                    {MonsterChoices.conditions.map((condition: ConditionKind) => (
                        <ChoiceCheckbox
                            key={condition}
                            isChosen={definition.condition_immunities.includes(condition)}
                            onToggle={(): void => toggleConditionImmunity(condition)}
                        >
                            <span className="capitalized">{condition}</span>
                        </ChoiceCheckbox>
                    ))}
                    <ChoiceCheckbox
                        isChosen={definition.is_immune_to_exhaustion}
                        onToggle={(): void =>
                            draftStore.changeDefinition({
                                is_immune_to_exhaustion: !definition.is_immune_to_exhaustion,
                            })
                        }
                    >
                        Exhaustion
                    </ChoiceCheckbox>
                </div>
            </details>
            <details>
                <summary>Skills</summary>
                <div className="field-row">
                    {properties.skills.map((skill: SkillSummary) => (
                        <SelectField
                            key={skill.skill}
                            label={skill.display_name}
                            value={trainingIn(skill.skill)}
                            options={skillTrainings}
                            onChange={(training: SkillTraining): void => changeTraining(skill.skill, training)}
                        />
                    ))}
                </div>
            </details>
        </section>
    );
}
