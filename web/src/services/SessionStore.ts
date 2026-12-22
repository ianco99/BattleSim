import type { Credentials } from "../protocol/generated/Credentials";
import type { SignedInAccount } from "../protocol/generated/SignedInAccount";
import type { UserAccount } from "../protocol/generated/UserAccount";
import type { ApiClient } from "./ApiClient";
import { ApiRequestError } from "./ApiRequestError";
import { Store } from "./Store";

export type SessionState =
    | { status: "restoring" }
    | { status: "signed_out" }
    | { status: "unreachable"; message: string }
    | { status: "signed_in"; user: UserAccount; sessionToken: string };

export class SessionStore extends Store<SessionState> {
    private static readonly storageKey: string = "battlesim.session-token";
    private static readonly unauthorizedStatus: number = 401;

    private readonly apiClient: ApiClient;
    private readonly storage: Storage;

    public constructor(apiClient: ApiClient, storage: Storage) {
        super({ status: "restoring" });
        this.apiClient = apiClient;
        this.storage = storage;
        this.apiClient.onSessionRejected((): void => this.forgetSession());
    }

    public async restore(): Promise<void> {
        const sessionToken: string | null = this.storage.getItem(SessionStore.storageKey);
        if (sessionToken === null) {
            this.setState({ status: "signed_out" });
            return;
        }

        this.setState({ status: "restoring" });
        this.apiClient.setSessionToken(sessionToken);
        try {
            const user: UserAccount = await this.apiClient.get<UserAccount>("/auth/me");
            this.setState({ status: "signed_in", user, sessionToken });
        } catch (error: unknown) {
            const isRejected: boolean =
                error instanceof ApiRequestError && error.status === SessionStore.unauthorizedStatus;
            if (!isRejected)
                this.setState({ status: "unreachable", message: ApiRequestError.messageOf(error) });
        }
    }

    public async register(credentials: Credentials): Promise<void> {
        this.openSession(await this.apiClient.post<SignedInAccount>("/auth/register", credentials));
    }

    public async signIn(credentials: Credentials): Promise<void> {
        this.openSession(await this.apiClient.post<SignedInAccount>("/auth/login", credentials));
    }

    public async signOut(): Promise<void> {
        try {
            await this.apiClient.postWithoutResponse("/auth/logout");
        } finally {
            this.forgetSession();
        }
    }

    private openSession(account: SignedInAccount): void {
        this.storage.setItem(SessionStore.storageKey, account.session_token);
        this.apiClient.setSessionToken(account.session_token);
        this.setState({ status: "signed_in", user: account.user, sessionToken: account.session_token });
    }

    private forgetSession(): void {
        this.storage.removeItem(SessionStore.storageKey);
        this.apiClient.setSessionToken(null);
        this.setState({ status: "signed_out" });
    }
}
