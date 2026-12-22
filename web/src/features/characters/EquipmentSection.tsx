import type { ReactElement } from "react";
import type { ArmorSummary } from "../../protocol/generated/ArmorSummary";
import type { CharacterAllowances } from "../../protocol/generated/CharacterAllowances";
import type { CharacterChoices } from "../../protocol/generated/CharacterChoices";
import type { CompendiumView } from "../../protocol/generated/CompendiumView";
import type { WeaponSummary } from "../../protocol/generated/WeaponSummary";
import type { CharacterDraftStore } from "./CharacterDraftStore";
import { ChoiceCheckbox } from "./ChoiceCheckbox";

export interface EquipmentSectionProperties {
    choices: CharacterChoices;
    allowances: CharacterAllowances;
    compendium: CompendiumView;
    draftStore: CharacterDraftStore;
}

export function EquipmentSection(properties: EquipmentSectionProperties): ReactElement {
    const { choices, allowances, compendium, draftStore }: EquipmentSectionProperties = properties;
    const trainedWeapons: WeaponSummary[] = compendium.weapons.filter((weapon: WeaponSummary): boolean =>
        allowances.trained_weapon_ids.includes(weapon.id),
    );
    const trainedArmors: ArmorSummary[] = compendium.armors.filter((armor: ArmorSummary): boolean =>
        allowances.trained_armor_ids.includes(armor.id),
    );
    const masterableWeapons: WeaponSummary[] = trainedWeapons.filter(
        (weapon: WeaponSummary): boolean => weapon.mastery !== null && choices.weapon_ids.includes(weapon.id),
    );

    return (
        <section className="card">
            <h2>Equipment</h2>
            <div className="field-row">
                <label className="field">
                    <span>Armor</span>
                    <select
                        value={choices.armor_id ?? ""}
                        onChange={(event): void =>
                            draftStore.changeChoices({ armor_id: event.target.value === "" ? null : event.target.value })
                        }
                    >
                        <option value="">No armor</option>
                        {trainedArmors.map((armor: ArmorSummary) => (
                            <option key={armor.id} value={armor.id}>
                                {armor.display_name} ({armor.category}, {armor.base_armor_class})
                            </option>
                        ))}
                    </select>
                </label>
                {allowances.can_use_shield && (
                    <ChoiceCheckbox
                        isChosen={choices.has_shield}
                        onToggle={(): void => draftStore.changeChoices({ has_shield: !choices.has_shield })}
                    >
                        Shield
                    </ChoiceCheckbox>
                )}
            </div>
            <h3>Weapons</h3>
            <div className="choice-grid">
                {trainedWeapons.map((weapon: WeaponSummary) => (
                    <ChoiceCheckbox
                        key={weapon.id}
                        isChosen={choices.weapon_ids.includes(weapon.id)}
                        title={`${weapon.damage}, ${weapon.range}${weapon.properties.length > 0 ? `, ${weapon.properties.join(", ")}` : ""}`}
                        onToggle={(): void => draftStore.toggle("weapon_ids", weapon.id)}
                    >
                        {weapon.display_name} <span className="hint">{weapon.damage}</span>
                    </ChoiceCheckbox>
                ))}
            </div>
            {allowances.mastered_weapon_count > 0 && (
                <>
                    <h3>Weapon mastery</h3>
                    <p className="hint">
                        Chosen: {choices.mastered_weapon_ids.length} of {allowances.mastered_weapon_count}, among the
                        weapons you carry
                    </p>
                    <div className="choice-grid">
                        {masterableWeapons.map((weapon: WeaponSummary) => (
                            <ChoiceCheckbox
                                key={weapon.id}
                                isChosen={choices.mastered_weapon_ids.includes(weapon.id)}
                                onToggle={(): void => draftStore.toggle("mastered_weapon_ids", weapon.id)}
                            >
                                {weapon.display_name} <span className="hint">{weapon.mastery}</span>
                            </ChoiceCheckbox>
                        ))}
                    </div>
                </>
            )}
        </section>
    );
}
