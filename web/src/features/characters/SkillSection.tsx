import type { ReactElement } from "react";
import type { CharacterAllowances } from "../../protocol/generated/CharacterAllowances";
import type { CharacterChoices } from "../../protocol/generated/CharacterChoices";
import type { SkillSummary } from "../../protocol/generated/SkillSummary";
import type { CharacterDraftStore } from "./CharacterDraftStore";
import { ChoiceCheckbox } from "./ChoiceCheckbox";

export interface SkillSectionProperties {
    choices: CharacterChoices;
    allowances: CharacterAllowances;
    skills: SkillSummary[];
    draftStore: CharacterDraftStore;
}

export function SkillSection(properties: SkillSectionProperties): ReactElement {
    const { choices, allowances, draftStore }: SkillSectionProperties = properties;
    const allowedCount: number = allowances.class_skill_count + allowances.free_skill_count;
    const isEverySkillOffered: boolean = allowances.free_skill_count > 0;
    const offeredSkills: SkillSummary[] = [];
    const proficientSkills: SkillSummary[] = [];
    for (const skill of properties.skills) {
        const isGranted: boolean = allowances.granted_skills.includes(skill.skill);
        const isChosen: boolean = choices.skills.includes(skill.skill);
        if (isGranted || isChosen)
            proficientSkills.push(skill);
        if (isChosen || (!isGranted && (isEverySkillOffered || allowances.class_skills.includes(skill.skill))))
            offeredSkills.push(skill);
    }

    return (
        <section className="card">
            <h2>Skills</h2>
            <p className="hint">
                Chosen: {choices.skills.length} of {allowedCount}
                {isEverySkillOffered && `, ${allowances.free_skill_count} of them outside the class list`}
            </p>
            <div className="choice-grid">
                {offeredSkills.map((skill: SkillSummary) => (
                    <ChoiceCheckbox
                        key={skill.skill}
                        isChosen={choices.skills.includes(skill.skill)}
                        onToggle={(): void => draftStore.toggle("skills", skill.skill)}
                    >
                        {skill.display_name}
                    </ChoiceCheckbox>
                ))}
            </div>
            {allowances.expertise_count > 0 && (
                <>
                    <h3>Expertise</h3>
                    <p className="hint">
                        Chosen: {choices.expert_skills.length} of {allowances.expertise_count}
                    </p>
                    <div className="choice-grid">
                        {proficientSkills.map((skill: SkillSummary) => (
                            <ChoiceCheckbox
                                key={skill.skill}
                                isChosen={choices.expert_skills.includes(skill.skill)}
                                onToggle={(): void => draftStore.toggle("expert_skills", skill.skill)}
                            >
                                {skill.display_name}
                            </ChoiceCheckbox>
                        ))}
                    </div>
                </>
            )}
        </section>
    );
}
