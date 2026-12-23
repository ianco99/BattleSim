import type { ReactElement } from "react";
import type { AttackDefinition } from "../../protocol/generated/AttackDefinition";
import type { MonsterDefinition } from "../../protocol/generated/MonsterDefinition";
import { AttackEditor } from "./AttackEditor";
import { HomebrewDraftStore } from "./HomebrewDraftStore";

export interface AttackSectionProperties {
    definition: MonsterDefinition;
    draftStore: HomebrewDraftStore;
}

export function AttackSection(properties: AttackSectionProperties): ReactElement {
    const { definition, draftStore }: AttackSectionProperties = properties;

    return (
        <section className="card">
            <h2>Attacks</h2>
            {definition.attacks.map((attack: AttackDefinition, attackIndex: number) => (
                <AttackEditor
                    key={attackIndex}
                    attack={attack}
                    onChange={(changedAttack: AttackDefinition): void =>
                        draftStore.changeAttack(attackIndex, changedAttack)
                    }
                    onRemove={(): void => draftStore.removeAttack(attackIndex)}
                />
            ))}
            <div className="button-row">
                <button
                    type="button"
                    className="quiet"
                    onClick={(): void =>
                        draftStore.changeDefinition({
                            attacks: [
                                ...definition.attacks,
                                HomebrewDraftStore.createAttack(`Attack ${definition.attacks.length + 1}`),
                            ],
                        })
                    }
                >
                    Add an attack
                </button>
            </div>
        </section>
    );
}
