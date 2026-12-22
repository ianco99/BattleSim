import { useEffect, useState, type ReactElement } from "react";
import { useNavigate, useParams, type NavigateFunction } from "react-router";
import { ErrorMessage } from "../../layout/ErrorMessage";
import { Notice } from "../../layout/Notice";
import type { CompendiumView } from "../../protocol/generated/CompendiumView";
import type { ApplicationServices } from "../../services/ApplicationServices";
import type { CompendiumState } from "../../services/CompendiumStore";
import { useServices } from "../../services/ServicesContext";
import { useStore } from "../../services/useStore";
import { StatBlockPanel } from "../sheets/StatBlockPanel";
import { AbilityScoreSection } from "./AbilityScoreSection";
import { CharacterDraftStore, type CharacterDraftState } from "./CharacterDraftStore";
import { EquipmentSection } from "./EquipmentSection";
import { FeatureList } from "./FeatureList";
import { IdentitySection } from "./IdentitySection";
import { OptionSection } from "./OptionSection";
import { SkillSection } from "./SkillSection";
import { SpellSection } from "./SpellSection";
import "./characters.css";

export function CharacterEditorPage(): ReactElement {
    const services: ApplicationServices = useServices();
    const navigate: NavigateFunction = useNavigate();
    const characterID: string | undefined = useParams().characterID;
    const [draftStore]: [CharacterDraftStore, unknown] = useState<CharacterDraftStore>(
        (): CharacterDraftStore => new CharacterDraftStore(services.apiClient, characterID ?? null),
    );
    const state: CharacterDraftState = useStore(draftStore);
    const compendiumState: CompendiumState = useStore(services.compendiumStore);

    useEffect((): (() => void) => {
        void draftStore.open();
        return (): void => draftStore.close();
    }, [draftStore]);

    const edition: CompendiumView["edition"] | null = state.draft?.edition ?? null;
    useEffect((): void => {
        if (edition !== null)
            void services.compendiumStore.load(edition);
    }, [edition, services]);

    const compendium: CompendiumView | undefined =
        edition === null ? undefined : compendiumState.compendiumByEdition.get(edition);
    if (state.draft === null || compendium === undefined)
        return <Notice title="Character" message={state.errorMessage ?? compendiumState.errorMessage ?? "Loading…"} />;

    async function save(): Promise<void> {
        const isSaved: boolean = await draftStore.save();
        if (isSaved)
            await navigate("/characters");
    }

    const allowances: NonNullable<CharacterDraftState["preview"]>["allowances"] | null =
        state.preview?.allowances ?? null;
    const isReady: boolean = state.preview?.sheet !== null && state.preview !== null;

    return (
        <main className="page">
            <div className="page-title">
                <h1>{state.draft.choices.name === "" ? "New character" : state.draft.choices.name}</h1>
                <button type="button" disabled={!isReady || state.isSaving} onClick={(): void => void save()}>
                    Save
                </button>
            </div>
            <ErrorMessage message={state.errorMessage ?? state.preview?.problem ?? null} />
            <div className="character-editor">
                <div className="character-choices">
                    <IdentitySection
                        draft={state.draft}
                        compendium={compendium}
                        draftStore={draftStore}
                        isEditionLocked={characterID !== undefined}
                    />
                    {allowances !== null && (
                        <>
                            <AbilityScoreSection
                                choices={state.draft.choices}
                                allowances={allowances}
                                draftStore={draftStore}
                            />
                            <SkillSection
                                choices={state.draft.choices}
                                allowances={allowances}
                                skills={compendium.skills}
                                draftStore={draftStore}
                            />
                            <OptionSection
                                choices={state.draft.choices}
                                optionGroups={allowances.option_groups}
                                draftStore={draftStore}
                            />
                            <EquipmentSection
                                choices={state.draft.choices}
                                allowances={allowances}
                                compendium={compendium}
                                draftStore={draftStore}
                            />
                            <SpellSection
                                choices={state.draft.choices}
                                allowances={allowances}
                                spells={compendium.spells}
                                draftStore={draftStore}
                            />
                        </>
                    )}
                </div>
                <div className="character-sheet">
                    {state.preview?.sheet === null || state.preview === null ? (
                        <section className="card">
                            <p className="hint">The sheet appears here once the choices are valid.</p>
                        </section>
                    ) : (
                        <>
                            <StatBlockPanel sheet={state.preview.sheet.stat_block} />
                            <FeatureList features={state.preview.sheet.features} />
                        </>
                    )}
                </div>
            </div>
        </main>
    );
}
