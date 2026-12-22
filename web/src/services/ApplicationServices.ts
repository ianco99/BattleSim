import { ApiClient } from "./ApiClient";
import { CompendiumStore } from "./CompendiumStore";
import { SessionStore } from "./SessionStore";

export class ApplicationServices {
    public readonly apiClient: ApiClient;
    public readonly sessionStore: SessionStore;
    public readonly compendiumStore: CompendiumStore;

    public constructor(apiBaseUrl: string, storage: Storage) {
        this.apiClient = new ApiClient(apiBaseUrl);
        this.sessionStore = new SessionStore(this.apiClient, storage);
        this.compendiumStore = new CompendiumStore(this.apiClient);
    }

    public start(): void {
        void this.sessionStore.restore();
    }
}
