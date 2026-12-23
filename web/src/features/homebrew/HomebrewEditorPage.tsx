import { useEffect, useState, type ChangeEvent, type ReactElement } from "react";
import { useNavigate, useParams, type NavigateFunction } from "react-router";
import { ErrorMessage } from "../../layout/ErrorMessage";
import { Notice } from "../../layout/Notice";
import type { CompendiumView } from "../../protocol/generated/CompendiumView";
import type { Edition } from "../../protocol/generated/Edition";
import type { ApplicationServices } from "../../services/ApplicationServices";
import type { CompendiumState } from "../../services/CompendiumStore";
import { useServices } from "../../services/ServicesContext";
import { useStore } from "../../services/useStore";
import { StatBlockPanel } from "../sheets/StatBlockPanel";
import { AttackSection } from "./AttackSection";
import { BasicsSection } from "./BasicsSection";
import { DefenseSection } from "./DefenseSection";
import { HomebrewDraftStore, type HomebrewDraftState } from "./HomebrewDraftStore";
import { JsonSection } from "./JsonSection";
import { ManualFeatureList } from "./ManualFeatureList";
import { MultiattackSection } from "./MultiattackSection";
import { SpecialActionSection } from "./SpecialActionSection";
import { SpellcastingSection } from "./SpellcastingSection";
import { StartingPointSection } from "./StartingPointSection";
import { TraitSection } from "./TraitSection";
import "../characters/characters.css";
import "./homebrew.css";

const editions: readonly Edition[] = ["srd-5.1", "srd-5.2"];

export function HomebrewEditorPage(): ReactElement {
    const services: ApplicationServices = useServices();
    const navigate: NavigateFunction = useNavigate();
    const homebrewMonsterID: string | undefined = useParams().homebrewMonsterID;
    const [draftStore]: [HomebrewDraftStore, unknown] = useState<HomebrewDraftStore>(
        (): HomebrewDraftStore => new HomebrewDraftStore(services.apiClient, homebrewMonsterID ?? null),
    );
    const state: HomebrewDraftState = useStore(draftStore);
    const compendiumState: CompendiumState = useStore(services.compendiumStore);

    useEffect((): (() => void) => {
        void draftStore.open();
        return (): void => draftStore.close();
    }, [draftStore]);

    const edition: Edition | null = state.draft?.edition ?? null;
    useEffect((): void => {
        if (edition !== null)
            void services.compendiumStore.load(edition);
    }, [edition, services]);

    const compendium: CompendiumView | undefined =
        edition === null ? undefined : compendiumState.compendiumByEdition.get(edition);
    if (state.draft === null || compendium === undefined)
        return <Notice title="Monster" message={state.errorMessage ?? compendiumState.errorMessage ?? "Loading…"} />;

    async function save(): Promise<void> {
        const isSaved: boolean = await draftStore.save();
        if (isSaved)
            await navigate("/homebrew");
    }

    const sheet: NonNullable<HomebrewDraftState["preview"]>["sheet"] = state.preview?.sheet ?? null;

    return (
        <main className="page">
            <div className="page-title">
                <h1>{state.draft.definition.display_name === "" ? "New monster" : state.draft.definition.display_name}</h1>
                <button type="button" disabled={sheet === null || state.isSaving} onClick={(): void => void save()}>
                    Save
                </button>
            </div>
            <ErrorMessage message={state.errorMessage ?? state.preview?.problem ?? null} />
            <div className="character-editor">
                <div className="character-choices">
                    <section className="card">
                        <fieldset className="edition-choice">
                            <legend>Rules</legend>
                            {editions.map((candidate: Edition) => (
                                <label key={candidate} className="choice">
                                    <input
                                        type="radio"
                                        name="edition"
                                        checked={candidate === edition}
                                        onChange={(event: ChangeEvent<HTMLInputElement>): void => {
                                            if (event.target.checked)
                                                draftStore.changeEdition(candidate);
                                        }}
                                    />
                                    <span>{candidate === "srd-5.1" ? "2014" : "2024"}</span>
                                </label>
                            ))}
                        </fieldset>
                    </section>
                    <StartingPointSection
                        monsters={compendium.monsters}
                        missingParts={state.missingParts}
                        draftStore={draftStore}
                    />
                    <BasicsSection definition={state.draft.definition} draftStore={draftStore} />
                    <DefenseSection
                        definition={state.draft.definition}
                        skills={compendium.skills}
                        draftStore={draftStore}
                    />
                    <AttackSection definition={state.draft.definition} draftStore={draftStore} />
                    <MultiattackSection definition={state.draft.definition} draftStore={draftStore} />
                    <SpecialActionSection definition={state.draft.definition} draftStore={draftStore} />
                    <TraitSection definition={state.draft.definition} draftStore={draftStore} />
                    <SpellcastingSection
                        definition={state.draft.definition}
                        spells={compendium.spells}
                        draftStore={draftStore}
                    />
                    <JsonSection
                        key={state.revision}
                        definition={state.draft.definition}
                        draftStore={draftStore}
                    />
                </div>
                <div className="character-sheet">
                    {sheet === null ? (
                        <section className="card">
                            <p className="hint">The stat block appears here once the monster is valid.</p>
                        </section>
                    ) : (
                        <>
                            <StatBlockPanel sheet={sheet} />
                            <ManualFeatureList features={state.preview?.manual_features ?? []} />
                        </>
                    )}
                </div>
            </div>
        </main>
    );
}
