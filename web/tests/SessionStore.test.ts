import { beforeEach, expect, test, vi } from "vitest";
import { ApiClient } from "../src/services/ApiClient";
import { SessionStore } from "../src/services/SessionStore";
import { FakeServer } from "./FakeServer";
import { FakeStorage } from "./FakeStorage";

const storageKey: string = "battlesim.session-token";
const user: { id: number; username: string } = { id: 7, username: "aldric" };

let server: FakeServer;
let storage: FakeStorage;
let apiClient: ApiClient;
let sessionStore: SessionStore;

beforeEach((): void => {
    server = new FakeServer();
    vi.stubGlobal("fetch", server.fetch);
    storage = new FakeStorage();
    apiClient = new ApiClient(FakeServer.baseUrl);
    sessionStore = new SessionStore(apiClient, storage);
});

test("without a stored token the user is signed out", async (): Promise<void> => {
    await sessionStore.restore();
    expect(sessionStore.getState().status).toBe("signed_out");
    expect(server.receivedRequests).toHaveLength(0);
});

test("a stored token is checked and restores the session", async (): Promise<void> => {
    storage.setItem(storageKey, "stored-token");
    server.answer("GET", "/auth/me", 200, user);
    await sessionStore.restore();
    expect(sessionStore.getState()).toEqual({ status: "signed_in", user, sessionToken: "stored-token" });
    expect(server.receivedRequests[0]?.authorization).toBe("Bearer stored-token");
});

test("a token the server rejects is forgotten", async (): Promise<void> => {
    storage.setItem(storageKey, "expired-token");
    server.answer("GET", "/auth/me", 401, { message: "Sign in first" });
    await sessionStore.restore();
    expect(sessionStore.getState().status).toBe("signed_out");
    expect(storage.getItem(storageKey)).toBeNull();
});

test("a server that is down does not sign the user out", async (): Promise<void> => {
    storage.setItem(storageKey, "stored-token");
    await sessionStore.restore();
    expect(sessionStore.getState().status).toBe("unreachable");
    expect(storage.getItem(storageKey)).toBe("stored-token");
});

test("signing in stores the token and signing out forgets it", async (): Promise<void> => {
    server.answer("POST", "/auth/login", 200, { session_token: "new-token", user });
    server.answer("POST", "/auth/logout", 204, null);
    await sessionStore.signIn({ username: "aldric", password: "a test password" });
    expect(sessionStore.getState().status).toBe("signed_in");
    expect(storage.getItem(storageKey)).toBe("new-token");

    await sessionStore.signOut();
    expect(server.receivedRequests[1]?.authorization).toBe("Bearer new-token");
    expect(sessionStore.getState().status).toBe("signed_out");
    expect(storage.getItem(storageKey)).toBeNull();
});

test("wrong credentials show the message of the server", async (): Promise<void> => {
    server.answer("POST", "/auth/login", 401, { message: "The username or the password is wrong" });
    await expect(sessionStore.signIn({ username: "aldric", password: "wrong" })).rejects.toThrow(
        "The username or the password is wrong",
    );
});

test("any rejected request ends the session", async (): Promise<void> => {
    server.answer("POST", "/auth/login", 200, { session_token: "new-token", user });
    server.answer("GET", "/characters", 401, { message: "Sign in first" });
    await sessionStore.signIn({ username: "aldric", password: "a test password" });
    await expect(apiClient.get<unknown>("/characters")).rejects.toThrow("Sign in first");
    expect(sessionStore.getState().status).toBe("signed_out");
});
