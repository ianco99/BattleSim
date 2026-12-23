import type { ReactElement } from "react";
import { NumberField } from "../../layout/NumberField";
import { SelectField } from "../../layout/SelectField";
import { TextField } from "../../layout/TextField";
import type { Ability } from "../../protocol/generated/Ability";
import type { CreatureSize } from "../../protocol/generated/CreatureSize";
import type { CreatureType } from "../../protocol/generated/CreatureType";
import type { MonsterDefinition } from "../../protocol/generated/MonsterDefinition";
import type { MovementKind } from "../../protocol/generated/MovementKind";
import type { SpecialSpeed } from "../../protocol/generated/SpecialSpeed";
import { ChoiceCheckbox } from "../characters/ChoiceCheckbox";
import type { HomebrewDraftStore } from "./HomebrewDraftStore";
import { MonsterChoices } from "./MonsterChoices";

export interface BasicsSectionProperties {
    definition: MonsterDefinition;
    draftStore: HomebrewDraftStore;
}

const highestArmorClass: number = 40;
const mostHitPoints: number = 10000;
const fastestSpeed: number = 500;
const highestAbilityScore: number = 30;

export function BasicsSection(properties: BasicsSectionProperties): ReactElement {
    const { definition, draftStore }: BasicsSectionProperties = properties;

    function speedOf(movementKind: MovementKind): number {
        const specialSpeed: SpecialSpeed | undefined = definition.special_speeds.find(
            (candidate: SpecialSpeed) => candidate.movement_kind === movementKind,
        );
        return specialSpeed?.in_feet ?? 0;
    }

    function changeSpeed(movementKind: MovementKind, inFeet: number): void {
        const specialSpeeds: SpecialSpeed[] = [];
        for (const specialSpeed of definition.special_speeds) {
            if (specialSpeed.movement_kind !== movementKind)
                specialSpeeds.push(specialSpeed);
        }
        if (inFeet > 0)
            specialSpeeds.push({ movement_kind: movementKind, in_feet: inFeet });
        draftStore.changeDefinition({ special_speeds: specialSpeeds });
    }

    return (
        <section className="card">
            <h2>Basics</h2>
            <TextField
                label="Name"
                value={definition.display_name}
                onChange={(name: string): void => draftStore.changeDefinition({ display_name: name })}
            />
            <div className="field-row">
                <SelectField
                    label="Size"
                    value={definition.size}
                    options={MonsterChoices.sizes}
                    onChange={(size: CreatureSize): void => draftStore.changeDefinition({ size })}
                />
                <SelectField
                    label="Type"
                    value={definition.creature_type}
                    options={MonsterChoices.creatureTypes}
                    onChange={(creatureType: CreatureType): void =>
                        draftStore.changeDefinition({ creature_type: creatureType })
                    }
                />
                <SelectField
                    label="Challenge rating"
                    value={definition.challenge_rating}
                    options={MonsterChoices.challengeRatings}
                    onChange={(challengeRating: string): void =>
                        draftStore.changeDefinition({ challenge_rating: challengeRating })
                    }
                />
                <NumberField
                    label="Armor class"
                    value={definition.armor_class}
                    minimum={1}
                    maximum={highestArmorClass}
                    onChange={(armorClass: number): void => draftStore.changeDefinition({ armor_class: armorClass })}
                />
                <NumberField
                    label="Hit points"
                    value={definition.hit_points.average}
                    minimum={1}
                    maximum={mostHitPoints}
                    onChange={(average: number): void =>
                        draftStore.changeDefinition({ hit_points: { average, dice: null } })
                    }
                />
            </div>
            <ChoiceCheckbox
                isChosen={definition.is_wearing_armor}
                onToggle={(): void => draftStore.changeDefinition({ is_wearing_armor: !definition.is_wearing_armor })}
            >
                It wears armor
            </ChoiceCheckbox>
            <h3>Speed in feet</h3>
            <div className="field-row">
                <NumberField
                    label="Walking"
                    value={definition.speed_in_feet}
                    minimum={0}
                    maximum={fastestSpeed}
                    onChange={(speed: number): void => draftStore.changeDefinition({ speed_in_feet: speed })}
                />
                {MonsterChoices.movementKinds.map((movementKind: MovementKind) => (
                    <NumberField
                        key={movementKind}
                        label={movementKind}
                        value={speedOf(movementKind)}
                        minimum={0}
                        maximum={fastestSpeed}
                        onChange={(speed: number): void => changeSpeed(movementKind, speed)}
                    />
                ))}
            </div>
            <h3>Ability scores</h3>
            <div className="ability-grid">
                {MonsterChoices.abilities.map((ability: Ability) => (
                    <NumberField
                        key={ability}
                        label={ability}
                        value={definition.ability_scores[ability]}
                        minimum={1}
                        maximum={highestAbilityScore}
                        onChange={(score: number): void =>
                            draftStore.changeDefinition({
                                ability_scores: { ...definition.ability_scores, [ability]: score },
                            })
                        }
                    />
                ))}
            </div>
        </section>
    );
}
