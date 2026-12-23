import { beforeEach, describe, expect, test } from "vitest";
import type { AimTool } from "../src/features/room/TableTool";
import { TableToolStore } from "../src/features/room/TableToolStore";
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
            },
            {
                type: "preview",
                request_id: 2,
                preview: { move: { combatant_id: 1, waypoints: [{ x_in_feet: 15, y_in_feet: 0 }] } },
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
});
