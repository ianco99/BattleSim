import type { ReactElement } from "react";
import type { MonsterDefinition } from "../../protocol/generated/MonsterDefinition";
import type { SpecialActionDefinition } from "../../protocol/generated/SpecialActionDefinition";
import { HomebrewDraftStore } from "./HomebrewDraftStore";
import { SpecialActionEditor } from "./SpecialActionEditor";

export interface SpecialActionSectionProperties {
    definition: MonsterDefinition;
    draftStore: HomebrewDraftStore;
}

export function SpecialActionSection(properties: SpecialActionSectionProperties): ReactElement {
    const { definition, draftStore }: SpecialActionSectionProperties = properties;

    return (
        <section className="card">
            <h2>Special actions</h2>
            <p className="hint">Breath weapons, frightful presences, legendary actions and everything else it can do.</p>
            {definition.special_actions.map((specialAction: SpecialActionDefinition, actionIndex: number) => (
                <SpecialActionEditor
                    key={actionIndex}
                    specialAction={specialAction}
                    actionIndex={actionIndex}
                    resources={definition.resources}
                    draftStore={draftStore}
                />
            ))}
            <div className="button-row">
                <button
                    type="button"
                    className="quiet"
                    onClick={(): void =>
                        draftStore.changeDefinition({
                            special_actions: [
                                ...definition.special_actions,
                                HomebrewDraftStore.createSpecialAction(
                                    `Special action ${definition.special_actions.length + 1}`,
                                ),
                            ],
                        })
                    }
                >
                    Add a special action
                </button>
            </div>
        </section>
    );
}
