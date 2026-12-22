import type { CompendiumView } from "../protocol/generated/CompendiumView";
import type { Edition } from "../protocol/generated/Edition";
import type { ApiClient } from "./ApiClient";
import { ApiRequestError } from "./ApiRequestError";
import { Store } from "./Store";

export interface CompendiumState {
    compendiumByEdition: ReadonlyMap<Edition, CompendiumView>;
    errorMessage: string | null;
}

export class CompendiumStore extends Store<CompendiumState> {
    private readonly apiClient: ApiClient;
    private readonly requestedEditions: Set<Edition> = new Set<Edition>();

    public constructor(apiClient: ApiClient) {
        super({ compendiumByEdition: new Map<Edition, CompendiumView>(), errorMessage: null });
        this.apiClient = apiClient;
    }

    public async load(edition: Edition): Promise<void> {
        if (this.requestedEditions.has(edition))
            return;

        this.requestedEditions.add(edition);
        try {
            const compendium: CompendiumView = await this.apiClient.get<CompendiumView>(`/compendium/${edition}`);
            const compendiumByEdition: Map<Edition, CompendiumView> = new Map<Edition, CompendiumView>(
                this.getState().compendiumByEdition,
            );
            compendiumByEdition.set(edition, compendium);
            this.setState({ compendiumByEdition, errorMessage: null });
        } catch (error: unknown) {
            this.requestedEditions.delete(edition);
            this.setState({ ...this.getState(), errorMessage: ApiRequestError.messageOf(error) });
        }
    }
}
