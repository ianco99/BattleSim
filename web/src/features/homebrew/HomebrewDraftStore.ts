import type { AttackDefinition } from "../../protocol/generated/AttackDefinition";
import type { Edition } from "../../protocol/generated/Edition";
import type { HomebrewMonsterDraft } from "../../protocol/generated/HomebrewMonsterDraft";
import type { HomebrewMonsterPreview } from "../../protocol/generated/HomebrewMonsterPreview";
import type { HomebrewMonsterView } from "../../protocol/generated/HomebrewMonsterView";
import type { MonsterDefinition } from "../../protocol/generated/MonsterDefinition";
import type { MultiattackPart } from "../../protocol/generated/MultiattackPart";
import type { ResourcePool } from "../../protocol/generated/ResourcePool";
import type { SpecialActionDefinition } from "../../protocol/generated/SpecialActionDefinition";
import type { StatBlockTextView } from "../../protocol/generated/StatBlockTextView";
import type { ApiClient } from "../../services/ApiClient";
import { ApiRequestError } from "../../services/ApiRequestError";
import { Store } from "../../services/Store";

export interface HomebrewDraftState {
    draft: HomebrewMonsterDraft | null;
    revision: number;
    preview: HomebrewMonsterPreview | null;
    missingParts: readonly string[];
    isSaving: boolean;
    errorMessage: string | null;
}

export class HomebrewDraftStore extends Store<HomebrewDraftState> {
    public static readonly legendaryActions: string = "Legendary Actions";
    private static readonly previewDelayInMilliseconds: number = 200;
    private static readonly monstersPath: string = "/homebrew/monsters";
    private static readonly legendaryActionUses: number = 3;

    private readonly apiClient: ApiClient;
    private readonly homebrewMonsterID: string | null;
    private previewTimer: number | null = null;
    private latestPreviewNumber: number = 0;

    public constructor(apiClient: ApiClient, homebrewMonsterID: string | null) {
        super({
            draft: null,
            revision: 0,
            preview: null,
            missingParts: [],
            isSaving: false,
            errorMessage: null,
        });
        this.apiClient = apiClient;
        this.homebrewMonsterID = homebrewMonsterID;
    }

    public async open(): Promise<void> {
        if (this.homebrewMonsterID === null) {
            this.replaceDraft({ edition: "srd-5.2", definition: HomebrewDraftStore.createDefinition() });
            return;
        }

        try {
            const monster: HomebrewMonsterView = await this.apiClient.get<HomebrewMonsterView>(
                `${HomebrewDraftStore.monstersPath}/${this.homebrewMonsterID}`,
            );
            this.replaceDraft({ edition: monster.edition, definition: monster.definition });
        } catch (error: unknown) {
            this.showProblem(error);
        }
    }

    public close(): void {
        if (this.previewTimer !== null)
            window.clearTimeout(this.previewTimer);
        this.latestPreviewNumber += 1;
    }

    public changeEdition(edition: Edition): void {
        const draft: HomebrewMonsterDraft | null = this.getState().draft;
        if (draft !== null)
            this.changeDraft({ edition, definition: draft.definition });
    }

    public changeDefinition(changes: Partial<MonsterDefinition>): void {
        const draft: HomebrewMonsterDraft | null = this.getState().draft;
        if (draft !== null)
            this.changeDraft({ edition: draft.edition, definition: { ...draft.definition, ...changes } });
    }

    public async copyMonster(monsterID: string): Promise<void> {
        const draft: HomebrewMonsterDraft | null = this.getState().draft;
        if (draft === null)
            return;

        try {
            const definition: MonsterDefinition = await this.apiClient.get<MonsterDefinition>(
                `/compendium/${draft.edition}/monsters/${encodeURIComponent(monsterID)}`,
            );
            this.replaceDraft({ edition: draft.edition, definition });
        } catch (error: unknown) {
            this.showProblem(error);
        }
    }

    public async readText(text: string): Promise<void> {
        const draft: HomebrewMonsterDraft | null = this.getState().draft;
        if (draft === null)
            return;

        try {
            const reading: StatBlockTextView = await this.apiClient.post<StatBlockTextView>(
                `${HomebrewDraftStore.monstersPath}/read-text`,
                { edition: draft.edition, text },
            );
            this.replaceDraft({ edition: draft.edition, definition: reading.definition });
            this.setState({ ...this.getState(), missingParts: reading.missing_parts });
        } catch (error: unknown) {
            this.showProblem(error);
        }
    }

    public async readJson(text: string): Promise<void> {
        const draft: HomebrewMonsterDraft | null = this.getState().draft;
        if (draft === null)
            return;

        try {
            const written: unknown = JSON.parse(text);
            const definition: MonsterDefinition = await this.apiClient.post<MonsterDefinition>(
                `${HomebrewDraftStore.monstersPath}/read-json`,
                { edition: draft.edition, definition: written },
            );
            this.replaceDraft({ edition: draft.edition, definition });
        } catch (error: unknown) {
            this.showProblem(error);
        }
    }

    public changeAttack(attackIndex: number, attack: AttackDefinition): void {
        const definition: MonsterDefinition | null = this.getState().draft?.definition ?? null;
        if (definition === null)
            return;

        const previousName: string = definition.attacks[attackIndex]?.name ?? attack.name;
        this.changeDefinition({
            attacks: definition.attacks.with(attackIndex, attack),
            multiattack: HomebrewDraftStore.renameOption(definition.multiattack, previousName, attack.name),
        });
    }

    public removeAttack(attackIndex: number): void {
        const definition: MonsterDefinition | null = this.getState().draft?.definition ?? null;
        if (definition === null)
            return;

        const removedName: string = definition.attacks[attackIndex]?.name ?? "";
        this.changeDefinition({
            attacks: definition.attacks.toSpliced(attackIndex, 1),
            multiattack: HomebrewDraftStore.renameOption(definition.multiattack, removedName, null),
        });
    }

    public changeSpecialAction(actionIndex: number, specialAction: SpecialActionDefinition): void {
        const definition: MonsterDefinition | null = this.getState().draft?.definition ?? null;
        if (definition === null)
            return;

        const previousAction: SpecialActionDefinition | undefined = definition.special_actions[actionIndex];
        const previousName: string = previousAction?.name ?? specialAction.name;
        const specialActions: SpecialActionDefinition[] = definition.special_actions.with(actionIndex, specialAction);
        this.changeDefinition({
            special_actions: specialActions,
            resources: HomebrewDraftStore.withoutAbandonedResource(
                definition.resources,
                previousAction,
                specialActions,
            ),
            multiattack: HomebrewDraftStore.renameOption(definition.multiattack, previousName, specialAction.name),
        });
    }

    public removeSpecialAction(actionIndex: number): void {
        const definition: MonsterDefinition | null = this.getState().draft?.definition ?? null;
        if (definition === null)
            return;

        const removedAction: SpecialActionDefinition | undefined = definition.special_actions[actionIndex];
        const removedName: string = removedAction?.name ?? "";
        const specialActions: SpecialActionDefinition[] = definition.special_actions.toSpliced(actionIndex, 1);
        this.changeDefinition({
            special_actions: specialActions,
            resources: HomebrewDraftStore.withoutAbandonedResource(
                definition.resources,
                removedAction,
                specialActions,
            ),
            multiattack: HomebrewDraftStore.renameOption(definition.multiattack, removedName, null),
        });
    }

    public limitSpecialAction(actionIndex: number, usesPerDay: number): void {
        const definition: MonsterDefinition | null = this.getState().draft?.definition ?? null;
        const specialAction: SpecialActionDefinition | undefined = definition?.special_actions[actionIndex];
        if (definition === null || specialAction === undefined)
            return;

        if (usesPerDay === 0) {
            this.changeSpecialAction(actionIndex, { ...specialAction, resource_cost: null });
            return;
        }

        const resourceName: string = specialAction.resource_cost?.resource ?? specialAction.name;
        const resources: ResourcePool[] = HomebrewDraftStore.withoutResource(definition.resources, resourceName);
        resources.push({ name: resourceName, maximum: usesPerDay, is_regained_each_turn: false });
        this.changeDefinition({
            resources,
            special_actions: definition.special_actions.with(actionIndex, {
                ...specialAction,
                resource_cost: { resource: resourceName, amount: specialAction.resource_cost?.amount ?? 1 },
            }),
        });
    }

    public makeLegendary(actionIndex: number, costInUses: number): void {
        const definition: MonsterDefinition | null = this.getState().draft?.definition ?? null;
        const specialAction: SpecialActionDefinition | undefined = definition?.special_actions[actionIndex];
        if (definition === null || specialAction === undefined)
            return;

        const resources: ResourcePool[] = [...definition.resources];
        const hasPool: boolean = resources.some(
            (resource: ResourcePool) => resource.name === HomebrewDraftStore.legendaryActions,
        );
        if (!hasPool)
            resources.push({
                name: HomebrewDraftStore.legendaryActions,
                maximum: HomebrewDraftStore.legendaryActionUses,
                is_regained_each_turn: true,
            });
        this.changeDefinition({
            resources,
            special_actions: definition.special_actions.with(actionIndex, {
                ...specialAction,
                cost: "legendary",
                resource_cost: { resource: HomebrewDraftStore.legendaryActions, amount: costInUses },
            }),
        });
    }

    public async save(): Promise<boolean> {
        const draft: HomebrewMonsterDraft | null = this.getState().draft;
        if (draft === null || this.getState().isSaving)
            return false;

        this.setState({ ...this.getState(), isSaving: true, errorMessage: null });
        try {
            if (this.homebrewMonsterID === null)
                await this.apiClient.post<HomebrewMonsterView>(HomebrewDraftStore.monstersPath, draft);
            else
                await this.apiClient.put<HomebrewMonsterView>(
                    `${HomebrewDraftStore.monstersPath}/${this.homebrewMonsterID}`,
                    draft,
                );
            this.setState({ ...this.getState(), isSaving: false });
            return true;
        } catch (error: unknown) {
            this.setState({ ...this.getState(), isSaving: false });
            this.showProblem(error);
            return false;
        }
    }

    private replaceDraft(draft: HomebrewMonsterDraft): void {
        this.setState({ ...this.getState(), revision: this.getState().revision + 1, missingParts: [] });
        this.changeDraft(draft);
    }

    private changeDraft(draft: HomebrewMonsterDraft): void {
        this.setState({ ...this.getState(), draft, errorMessage: null });
        if (this.previewTimer !== null)
            window.clearTimeout(this.previewTimer);
        this.previewTimer = window.setTimeout(
            (): void => void this.requestPreview(draft),
            HomebrewDraftStore.previewDelayInMilliseconds,
        );
    }

    private async requestPreview(draft: HomebrewMonsterDraft): Promise<void> {
        this.latestPreviewNumber += 1;
        const previewNumber: number = this.latestPreviewNumber;
        try {
            const preview: HomebrewMonsterPreview = await this.apiClient.post<HomebrewMonsterPreview>(
                `${HomebrewDraftStore.monstersPath}/preview`,
                draft,
            );
            if (previewNumber === this.latestPreviewNumber)
                this.setState({ ...this.getState(), preview, errorMessage: null });
        } catch (error: unknown) {
            if (previewNumber === this.latestPreviewNumber)
                this.setState({
                    ...this.getState(),
                    preview: null,
                    errorMessage: ApiRequestError.messageOf(error),
                });
        }
    }

    private showProblem(error: unknown): void {
        this.setState({ ...this.getState(), errorMessage: ApiRequestError.messageOf(error) });
    }

    private static renameOption(
        multiattack: readonly MultiattackPart[],
        previousName: string,
        nextName: string | null,
    ): MultiattackPart[] {
        const parts: MultiattackPart[] = [];
        for (const part of multiattack) {
            const optionNames: string[] = [];
            for (const optionName of part.option_names) {
                if (optionName !== previousName)
                    optionNames.push(optionName);
                else if (nextName !== null)
                    optionNames.push(nextName);
            }
            if (optionNames.length > 0)
                parts.push({ ...part, option_names: optionNames });
        }
        return parts;
    }

    private static withoutAbandonedResource(
        resources: ResourcePool[],
        previousAction: SpecialActionDefinition | undefined,
        specialActions: readonly SpecialActionDefinition[],
    ): ResourcePool[] {
        const resourceName: string | undefined = previousAction?.resource_cost?.resource;
        const isStillUsed: boolean = specialActions.some(
            (specialAction: SpecialActionDefinition) => specialAction.resource_cost?.resource === resourceName,
        );
        if (resourceName === undefined || isStillUsed)
            return resources;
        return HomebrewDraftStore.withoutResource(resources, resourceName);
    }

    private static withoutResource(resources: readonly ResourcePool[], resourceName: string): ResourcePool[] {
        const otherResources: ResourcePool[] = [];
        for (const resource of resources) {
            if (resource.name !== resourceName)
                otherResources.push(resource);
        }
        return otherResources;
    }

    private static createDefinition(): MonsterDefinition {
        return {
            id: "",
            display_name: "",
            size: "medium",
            creature_type: "humanoid",
            challenge_rating: "1",
            armor_class: 12,
            is_wearing_armor: false,
            initiative_bonus: null,
            hit_points: { average: 20, dice: null },
            speed_in_feet: 30,
            special_speeds: [],
            ability_scores: {
                strength: 14,
                dexterity: 12,
                constitution: 12,
                intelligence: 10,
                wisdom: 10,
                charisma: 10,
            },
            saving_throw_proficiencies: [],
            skill_proficiencies: [],
            damage_affinities: {
                vulnerabilities: [],
                resistances: [],
                immunities: [],
                resistances_to_nonmagical_attacks: [],
                immunities_to_nonmagical_attacks: [],
            },
            condition_immunities: [],
            is_immune_to_exhaustion: false,
            traits: [],
            resources: [],
            bonus_action_options: [],
            attacks: [HomebrewDraftStore.createAttack("Claw")],
            multiattack: [],
            special_actions: [],
            spellcasting: null,
            manual_features: [],
        };
    }

    public static createAttack(name: string): AttackDefinition {
        return {
            name,
            range: { melee: { reach_in_feet: 5 } },
            attack_bonus: { calculated: { ability: "strength", is_proficient: true, extra_bonus: 0 } },
            recharge: null,
            cost: "action",
            is_finesse: false,
            hit_effects: [{ damage: { dice: "1d6+2", damage_type: "slashing" } }],
            miss_effects: [],
        };
    }

    public static createSpecialAction(name: string): SpecialActionDefinition {
        return {
            name,
            cost: "action",
            targeting: { area: { shape: { cone: { length_in_feet: 15 } }, is_sparing_allies: false } },
            range_in_feet: 0,
            recharge: { lowest_roll: 5 },
            resource_cost: null,
            spell_slot_level: null,
            effects: [
                {
                    require_saving_throw: {
                        saving_throw: { ability: "dexterity", difficulty_class: 12 },
                        failure_effects: [{ damage: { dice: "3d6", damage_type: "fire" } }],
                        is_damage_halved_on_success: true,
                    },
                },
            ],
            lasting_effects: [],
            duration: "instantaneous",
            end_triggers: [],
            manual_effect: null,
        };
    }
}
