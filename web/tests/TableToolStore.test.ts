import { beforeEach, describe, expect, test } from "vitest";
import { MapVector } from "../src/features/battlefield/MapVector";
import type { AimTool } from "../src/features/room/TableTool";
import { TableToolStore, type RefusedIntent } from "../src/features/room/TableToolStore";
import type { AreaPlacement } from "../src/protocol/generated/AreaPlacement";
import type { Intent } from "../src/protocol/generated/Intent";
import type { TableRequest } from "../src/protocol/generated/TableRequest";
import { RoomConnection } from "../src/services/RoomConnection";
import { FakeSocket } from "./FakeSocket";
import { SampleTable } from "./SampleTable";

describe("TableToolStore", () => {
    let socket: FakeSocket;
    let toolStore: TableToolStore;

    beforeEach(() => {
        socket = new FakeSocket();
        const connection: RoomConnection = new RoomConnection((): FakeSocket => socket, "token");
        connection.open();
        socket.finishOpening();
        socket.deliver(SampleTable.welcome([], false));
        socket.sentMessages.length = 0;
        toolStore = new TableToolStore(connection);
    });

    function spellTool(maximumCount: number, canRepeatTargets: boolean): AimTool {
        return {
            kind: "aim",
            combatantID: 1,
            name: "Sample spell",
            action: { kind: "spell", spellIndex: 4, castingLevel: 2 },
            targeting: {
                creatures: {
                    count: maximumCount,
                    can_repeat_targets: canRepeatTargets,
                    is_sight_required: false,
                    creature_type: null,
                },
            },
            normalRangeInFeet: 60,
            longestRangeInFeet: 60,
            maximumCount,
            chosenTargetIDs: [],
            wallStart: null,
        };
    }

    async function choose(targetID: number): Promise<void> {
        const tool = toolStore.getState().tool;
        if (tool.kind !== "aim")
            throw new Error("The store is not aiming");
        const choice: Promise<void> = toolStore.chooseTarget(tool, targetID);
        await Promise.race([choice, Promise.resolve()]);
    }

    test("asks for one preview at a time and keeps only the latest", async () => {
        toolStore.startMoving(1);
        const tool = toolStore.getState().tool;
        if (tool.kind !== "move")
            throw new Error("The store is not moving");

        toolStore.previewMove(tool, { x_in_feet: 5, y_in_feet: 0 });
        toolStore.previewMove(tool, { x_in_feet: 10, y_in_feet: 0 });
        toolStore.previewMove(tool, { x_in_feet: 15, y_in_feet: 0 });
        expect(socket.sentMessages.length).toBe(1);

        socket.deliver({
            type: "preview_ready",
            request_id: 1,
            preview: { target_ids: [], movement_cost_in_feet: 5, problem: null },
        });
        await Promise.resolve();
        await Promise.resolve();

        expect(socket.sentMessages).toEqual([
            {
                type: "preview",
                request_id: 1,
                preview: { move: { combatant_id: 1, waypoints: [{ x_in_feet: 5, y_in_feet: 0 }] } },
                is_free: false,
            },
            {
                type: "preview",
                request_id: 2,
                preview: { move: { combatant_id: 1, waypoints: [{ x_in_feet: 15, y_in_feet: 0 }] } },
                is_free: false,
            },
        ]);
    });

    test("sends the spell once every target is chosen", async () => {
        toolStore.use(spellTool(2, false));
        await choose(8);
        expect(socket.sentMessages).toEqual([]);

        await choose(9);
        expect(socket.sentMessages).toEqual([
            {
                type: "request",
                request_id: 1,
                request: {
                    submit_intent: {
                        intent: {
                            cast_spell: {
                                caster_id: 1,
                                spell_index: 4,
                                casting_level: 2,
                                aim: { creatures: { target_ids: [8, 9] } },
                            },
                        },
                    },
                },
            },
        ]);
    });

    test("a second click takes a target back unless the spell can repeat it", async () => {
        toolStore.use(spellTool(3, false));
        await choose(8);
        await choose(8);
        expect(toolStore.getState().tool).toMatchObject({ chosenTargetIDs: [] });

        toolStore.use(spellTool(3, true));
        await choose(8);
        await choose(8);
        expect(toolStore.getState().tool).toMatchObject({ chosenTargetIDs: [8, 8] });
    });

    test("uses an active spell again on the chosen target", async () => {
        toolStore.use({ ...spellTool(1, false), action: { kind: "spell_repeat", spellIndex: 4 } });
        await choose(8);
        expect(socket.sentMessages).toEqual([
            {
                type: "request",
                request_id: 1,
                request: {
                    submit_intent: {
                        intent: {
                            repeat_spell: { caster_id: 1, spell_index: 4, aim: { creatures: { target_ids: [8] } } },
                        },
                    },
                },
            },
        ]);
    });

    test("teleports to the chosen space", async () => {
        const tool: AimTool = {
            ...spellTool(1, false),
            targeting: "space",
        };
        void toolStore.confirmAim(tool, { space: { position: { x_in_feet: 20, y_in_feet: 35 } } });
        expect(socket.sentMessages).toMatchObject([
            {
                request: {
                    submit_intent: {
                        intent: { cast_spell: { aim: { space: { position: { x_in_feet: 20, y_in_feet: 35 } } } } },
                    },
                },
            },
        ]);
    });

    test("acts freely while limits are ignored, but still ends turns by the rules", () => {
        toolStore.ignoreLimits(true);
        void toolStore.submit({ stand_up: { combatant_id: 1 } });
        void toolStore.submit({ end_turn: { combatant_id: 1 } });

        expect(sentRequests()).toEqual([
            { command_battle: { command: { act_freely: { intent: { stand_up: { combatant_id: 1 } } } } } },
            { submit_intent: { intent: { end_turn: { combatant_id: 1 } } } },
        ]);
    });

    test("a refused action can be done anyway", async () => {
        const attack: Intent = { attack: { attacker_id: 1, target_id: 2, attack_index: 0 } };
        const submission: Promise<void> = toolStore.submit(attack);
        socket.deliver({ type: "request_rejected", request_id: 1, message: "Too far away" });
        await submission;

        const refusedIntent: RefusedIntent | null = toolStore.getState().refusedIntent;
        expect(refusedIntent).toEqual({ intent: attack, problem: "Too far away" });
        if (refusedIntent === null)
            return;

        void toolStore.submitAnyway(refusedIntent);
        expect(toolStore.getState().refusedIntent).toBeNull();
        expect(sentRequests()[1]).toEqual({ command_battle: { command: { act_freely: { intent: attack } } } });
    });

    test("the last creature added to a selection is the main one", () => {
        toolStore.select(3);
        toolStore.toggleSelected(5);
        expect(toolStore.getState()).toMatchObject({ selectedCombatantID: 5, selectedCombatantIDs: [3, 5] });

        toolStore.toggleSelected(5);
        expect(toolStore.getState()).toMatchObject({ selectedCombatantID: 3, selectedCombatantIDs: [3] });
    });

    test("shares a finished measurement with the table", () => {
        toolStore.measure([new MapVector(2.5, 2.5)]);
        const tool = toolStore.getState().tool;
        if (tool.kind !== "measure")
            throw new Error("The store is not measuring");

        toolStore.finishMeasuring(tool, new MapVector(17.5, 2.5));
        expect(socket.sentMessages).toEqual([
            {
                type: "point",
                pointer: {
                    ruler: {
                        points: [
                            { x_in_feet: 2.5, y_in_feet: 2.5 },
                            { x_in_feet: 17.5, y_in_feet: 2.5 },
                        ],
                    },
                },
            },
        ]);
    });

    test("a resized template stays where it was placed", () => {
        toolStore.startTemplate();
        const tool = toolStore.getState().tool;
        if (tool.kind !== "template")
            throw new Error("The store has no template");
        const placement: AreaPlacement = { at_point: { center: { x_in_feet: 20, y_in_feet: 20 } } };
        toolStore.placeTemplate(tool, placement);

        const placedTool = toolStore.getState().tool;
        if (placedTool.kind !== "template")
            throw new Error("The template is gone");
        toolStore.changeTemplate(placedTool, { sphere: { radius_in_feet: 10 } });
        expect(toolStore.getState().tool).toMatchObject({ shape: { sphere: { radius_in_feet: 10 } }, placement });

        toolStore.changeTemplate(placedTool, { cone: { length_in_feet: 10 } });
        expect(toolStore.getState().tool).toMatchObject({ placement: null });
    });

    function sentRequests(): TableRequest[] {
        const requests: TableRequest[] = [];
        for (const message of socket.sentMessages) {
            if (message.type === "request")
                requests.push(message.request);
        }
        return requests;
    }
});
