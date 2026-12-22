import { ApiClient } from "./ApiClient";
import { CompendiumStore } from "./CompendiumStore";
import { RoomConnection } from "./RoomConnection";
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

    public createRoomConnection(roomID: number, sessionToken: string): RoomConnection {
        return new RoomConnection(
            (): WebSocket => new WebSocket(this.apiClient.webSocketUrl(`/rooms/${roomID}/socket`)),
            sessionToken,
        );
    }

    public start(): void {
        this.apiClient.wakeServer().catch((): void => undefined);
        void this.sessionStore.restore();
    }
}
