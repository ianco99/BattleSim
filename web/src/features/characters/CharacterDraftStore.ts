import type { Ability } from "../../protocol/generated/Ability";
import type { AbilityScoreIncrease } from "../../protocol/generated/AbilityScoreIncrease";
import type { CharacterChoices } from "../../protocol/generated/CharacterChoices";
import type { CharacterDraft } from "../../protocol/generated/CharacterDraft";
import type { CharacterPreview } from "../../protocol/generated/CharacterPreview";
import type { CharacterView } from "../../protocol/generated/CharacterView";
import type { Edition } from "../../protocol/generated/Edition";
import type { ApiClient } from "../../services/ApiClient";
import { ApiRequestError } from "../../services/ApiRequestError";
import { Store } from "../../services/Store";

export type ChoiceListName =
    | "skills"
    | "expert_skills"
    | "option_ids"
    | "weapon_ids"
    | "mastered_weapon_ids"
    | "spell_ids";

export interface CharacterDraftState {
    draft: CharacterDraft | null;
    preview: CharacterPreview | null;
    isSaving: boolean;
    errorMessage: string | null;
}

export class CharacterDraftStore extends Store<CharacterDraftState> {
    private static readonly previewDelayInMilliseconds: number = 200;

    private readonly apiClient: ApiClient;
    private readonly characterID: string | null;
    private previewTimer: number | null = null;
    private latestPreviewNumber: number = 0;

    public constructor(apiClient: ApiClient, characterID: string | null) {
        super({ draft: null, preview: null, isSaving: false, errorMessage: null });
        this.apiClient = apiClient;
        this.characterID = characterID;
    }

    public async open(): Promise<void> {
        if (this.characterID === null) {
            this.changeDraft(CharacterDraftStore.createDraft("srd-5.2"));
            return;
        }

        try {
            const character: CharacterView = await this.apiClient.get<CharacterView>(
                `/characters/${this.characterID}`,
            );
            this.changeDraft({ edition: character.edition, choices: character.choices });
        } catch (error: unknown) {
            this.setState({ ...this.getState(), errorMessage: ApiRequestError.messageOf(error) });
        }
    }

    public close(): void {
        if (this.previewTimer !== null)
            window.clearTimeout(this.previewTimer);
        this.latestPreviewNumber += 1;
    }

    public changeEdition(edition: Edition): void {
        const draft: CharacterDraft | null = this.getState().draft;
        if (draft === null)
            return;

        const emptyDraft: CharacterDraft = CharacterDraftStore.createDraft(edition);
        this.changeDraft({
            edition,
            choices: {
                ...emptyDraft.choices,
                name: draft.choices.name,
                level: draft.choices.level,
                base_ability_scores: draft.choices.base_ability_scores,
            },
        });
    }

    public changeClass(classID: string): void {
        this.changeChoices({
            class_id: classID,
            skills: [],
            expert_skills: [],
            option_ids: [],
            weapon_ids: [],
            mastered_weapon_ids: [],
            armor_id: null,
            has_shield: false,
            spell_ids: [],
        });
    }

    public changeSpecies(speciesID: string): void {
        this.changeChoices({ species_id: speciesID, option_ids: [], ability_score_increases: [] });
    }

    public changeChoices(changes: Partial<CharacterChoices>): void {
        const draft: CharacterDraft | null = this.getState().draft;
        if (draft === null)
            return;

        this.changeDraft({ edition: draft.edition, choices: { ...draft.choices, ...changes } });
    }

    public changeAbilityScore(ability: Ability, score: number): void {
        const draft: CharacterDraft | null = this.getState().draft;
        if (draft === null)
            return;

        this.changeChoices({ base_ability_scores: { ...draft.choices.base_ability_scores, [ability]: score } });
    }

    public changeAbilityScoreIncrease(ability: Ability, amount: number): void {
        const draft: CharacterDraft | null = this.getState().draft;
        if (draft === null)
            return;

        const increases: AbilityScoreIncrease[] = [];
        for (const increase of draft.choices.ability_score_increases) {
            if (increase.ability !== ability)
                increases.push(increase);
        }
        if (amount > 0)
            increases.push({ ability, amount });
        this.changeChoices({ ability_score_increases: increases });
    }

    public toggle(listName: ChoiceListName, id: string): void {
        const draft: CharacterDraft | null = this.getState().draft;
        if (draft === null)
            return;

        const currentIDs: readonly string[] = draft.choices[listName];
        const nextIDs: string[] = [];
        for (const currentID of currentIDs) {
            if (currentID !== id)
                nextIDs.push(currentID);
        }
        if (nextIDs.length === currentIDs.length)
            nextIDs.push(id);
        this.changeChoices({ [listName]: nextIDs });
    }

    public async save(): Promise<boolean> {
        const draft: CharacterDraft | null = this.getState().draft;
        if (draft === null || this.getState().isSaving)
            return false;

        this.setState({ ...this.getState(), isSaving: true, errorMessage: null });
        try {
            if (this.characterID === null)
                await this.apiClient.post<CharacterView>("/characters", draft);
            else
                await this.apiClient.put<CharacterView>(`/characters/${this.characterID}`, draft);
            this.setState({ ...this.getState(), isSaving: false });
            return true;
        } catch (error: unknown) {
            this.setState({
                ...this.getState(),
                isSaving: false,
                errorMessage: ApiRequestError.messageOf(error),
            });
            return false;
        }
    }

    private changeDraft(draft: CharacterDraft): void {
        this.setState({ ...this.getState(), draft, errorMessage: null });
        if (this.previewTimer !== null)
            window.clearTimeout(this.previewTimer);
        this.previewTimer = window.setTimeout(
            (): void => void this.requestPreview(draft),
            CharacterDraftStore.previewDelayInMilliseconds,
        );
    }

    private async requestPreview(draft: CharacterDraft): Promise<void> {
        this.latestPreviewNumber += 1;
        const previewNumber: number = this.latestPreviewNumber;
        try {
            const preview: CharacterPreview = await this.apiClient.post<CharacterPreview>(
                "/characters/preview",
                draft,
            );
            if (previewNumber === this.latestPreviewNumber)
                this.setState({ ...this.getState(), preview, errorMessage: null });
        } catch (error: unknown) {
            if (previewNumber === this.latestPreviewNumber)
                this.setState({ ...this.getState(), errorMessage: ApiRequestError.messageOf(error) });
        }
    }

    private static createDraft(edition: Edition): CharacterDraft {
        return {
            edition,
            choices: {
                name: "",
                species_id: "human",
                class_id: "fighter",
                background_id: null,
                level: 1,
                base_ability_scores: {
                    strength: 15,
                    dexterity: 14,
                    constitution: 13,
                    intelligence: 12,
                    wisdom: 10,
                    charisma: 8,
                },
                ability_score_increases: [],
                skills: [],
                expert_skills: [],
                option_ids: [],
                weapon_ids: [],
                mastered_weapon_ids: [],
                armor_id: null,
                has_shield: false,
                spell_ids: [],
                maximum_hit_points: null,
            },
        };
    }
}
