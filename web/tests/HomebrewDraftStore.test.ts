import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { HomebrewDraftStore } from "../src/features/homebrew/HomebrewDraftStore";
import type { HomebrewMonsterPreview } from "../src/protocol/generated/HomebrewMonsterPreview";
import type { MonsterDefinition } from "../src/protocol/generated/MonsterDefinition";
import { ApiClient } from "../src/services/ApiClient";
import { FakeServer, type ReceivedRequest } from "./FakeServer";

const previewPath: string = "/homebrew/monsters/preview";
const refusal: HomebrewMonsterPreview = { sheet: null, manual_features: [], problem: "It needs a name" };

let server: FakeServer;
let apiClient: ApiClient;
let draftStore: HomebrewDraftStore;

function currentDefinition(): MonsterDefinition {
    const definition: MonsterDefinition | undefined = draftStore.getState().draft?.definition;
    if (definition === undefined)
        throw new Error("the draft is not open");
    return definition;
}

beforeEach(async (): Promise<void> => {
    vi.useFakeTimers();
    vi.stubGlobal("window", globalThis);
    server = new FakeServer();
    vi.stubGlobal("fetch", server.fetch);
    server.answer("POST", previewPath, 200, refusal);
    apiClient = new ApiClient(FakeServer.baseUrl);
    draftStore = new HomebrewDraftStore(apiClient, null);
    await draftStore.open();
});

afterEach((): void => {
    draftStore.close();
    vi.useRealTimers();
    vi.unstubAllGlobals();
});

test("quick changes ask for a single preview of the latest draft", async (): Promise<void> => {
    draftStore.changeDefinition({ display_name: "Mud" });
    draftStore.changeDefinition({ display_name: "Mud Chief" });
    await vi.advanceTimersByTimeAsync(1000);
    expect(server.receivedRequests).toHaveLength(1);
    expect(server.receivedRequests[0]?.body).toMatchObject({ definition: { display_name: "Mud Chief" } });
    expect(draftStore.getState().preview).toEqual(refusal);
});

test("renaming an attack renames it in the multiattack", (): void => {
    draftStore.changeDefinition({
        multiattack: [{ option_names: ["Claw"], count: 2, is_tradable_for_maneuver: false }],
    });
    draftStore.changeAttack(0, { ...HomebrewDraftStore.createAttack("Talon") });
    expect(currentDefinition().multiattack[0]?.option_names).toEqual(["Talon"]);
});

test("removing an attack removes the multiattack lines that only used it", (): void => {
    draftStore.changeDefinition({
        attacks: [HomebrewDraftStore.createAttack("Claw"), HomebrewDraftStore.createAttack("Bite")],
        multiattack: [
            { option_names: ["Claw"], count: 2, is_tradable_for_maneuver: false },
            { option_names: ["Claw", "Bite"], count: 1, is_tradable_for_maneuver: false },
        ],
    });
    draftStore.removeAttack(0);
    expect(currentDefinition().attacks.map((attack) => attack.name)).toEqual(["Bite"]);
    expect(currentDefinition().multiattack).toEqual([
        { option_names: ["Bite"], count: 1, is_tradable_for_maneuver: false },
    ]);
});

test("a daily limit creates a resource and removing the limit removes it", (): void => {
    draftStore.changeDefinition({ special_actions: [HomebrewDraftStore.createSpecialAction("Roar")] });
    draftStore.limitSpecialAction(0, 3);
    expect(currentDefinition().resources).toEqual([{ name: "Roar", maximum: 3, is_regained_each_turn: false }]);
    expect(currentDefinition().special_actions[0]?.resource_cost).toEqual({ resource: "Roar", amount: 1 });
    draftStore.limitSpecialAction(0, 0);
    expect(currentDefinition().resources).toEqual([]);
    expect(currentDefinition().special_actions[0]?.resource_cost).toBeNull();
});

test("removing a limited special action removes its resource", (): void => {
    draftStore.changeDefinition({ special_actions: [HomebrewDraftStore.createSpecialAction("Roar")] });
    draftStore.limitSpecialAction(0, 3);
    draftStore.removeSpecialAction(0);
    expect(currentDefinition().special_actions).toEqual([]);
    expect(currentDefinition().resources).toEqual([]);
});

test("a resource stays while another special action still uses it", (): void => {
    draftStore.changeDefinition({
        resources: [{ name: "Breath", maximum: 3, is_regained_each_turn: false }],
        special_actions: [
            { ...HomebrewDraftStore.createSpecialAction("Fire"), resource_cost: { resource: "Breath", amount: 1 } },
            { ...HomebrewDraftStore.createSpecialAction("Sleep"), resource_cost: { resource: "Breath", amount: 1 } },
        ],
    });
    draftStore.limitSpecialAction(0, 0);
    expect(currentDefinition().resources).toHaveLength(1);
    draftStore.removeSpecialAction(1);
    expect(currentDefinition().resources).toEqual([]);
});

test("legendary actions share one pool", (): void => {
    draftStore.changeDefinition({
        special_actions: [
            HomebrewDraftStore.createSpecialAction("Tail Sweep"),
            HomebrewDraftStore.createSpecialAction("Wing Beat"),
        ],
    });
    draftStore.makeLegendary(0, 1);
    draftStore.makeLegendary(1, 2);
    expect(currentDefinition().resources).toEqual([
        { name: HomebrewDraftStore.legendaryActions, maximum: 3, is_regained_each_turn: true },
    ]);
    expect(currentDefinition().special_actions[1]?.resource_cost?.amount).toBe(2);
});

test("a pasted text replaces the draft and names what was not found", async (): Promise<void> => {
    const definition: MonsterDefinition = { ...currentDefinition(), display_name: "Marsh Warden" };
    server.answer("POST", "/homebrew/monsters/read-text", 200, { definition, missing_parts: ["Speed"] });
    await draftStore.readText("Marsh Warden");
    expect(currentDefinition().display_name).toBe("Marsh Warden");
    expect(draftStore.getState().missingParts).toEqual(["Speed"]);
});

test("text that is not JSON changes nothing", async (): Promise<void> => {
    const definition: MonsterDefinition = currentDefinition();
    await draftStore.readJson("{ name: ");
    expect(currentDefinition()).toBe(definition);
    expect(draftStore.getState().errorMessage).not.toBeNull();
});

test("a new monster is created and an existing one is replaced", async (): Promise<void> => {
    const definition: MonsterDefinition = currentDefinition();
    server.answer("POST", "/homebrew/monsters", 201, { id: "abc", edition: "srd-5.2", definition });
    expect(await draftStore.save()).toBe(true);

    server.answer("GET", "/homebrew/monsters/abc", 200, { id: "abc", edition: "srd-5.1", definition });
    server.answer("PUT", "/homebrew/monsters/abc", 200, { id: "abc", edition: "srd-5.1", definition });
    const existingDraftStore: HomebrewDraftStore = new HomebrewDraftStore(apiClient, "abc");
    await existingDraftStore.open();
    expect(await existingDraftStore.save()).toBe(true);
    existingDraftStore.close();
    const lastRequest: ReceivedRequest | undefined = server.receivedRequests.at(-1);
    expect(lastRequest?.method).toBe("PUT");
    expect(lastRequest?.body).toMatchObject({ edition: "srd-5.1" });
});

test("a refused save keeps the draft and shows the reason", async (): Promise<void> => {
    server.answer("POST", "/homebrew/monsters", 422, { message: "It needs a name" });
    expect(await draftStore.save()).toBe(false);
    expect(draftStore.getState().errorMessage).toBe("It needs a name");
    expect(draftStore.getState().isSaving).toBe(false);
});
