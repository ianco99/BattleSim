import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import type { LogLine } from "../src/protocol/generated/LogLine";
import { RoomConnection } from "../src/services/RoomConnection";
import type { ShownPointer } from "../src/services/SharedPointerStore";
import { FakeSocket } from "./FakeSocket";
import { SampleTable } from "./SampleTable";

describe("RoomConnection", () => {
    let sockets: FakeSocket[];
    let connection: RoomConnection;

    beforeEach(() => {
        vi.useFakeTimers();
        sockets = [];
        connection = new RoomConnection((): FakeSocket => {
            const socket: FakeSocket = new FakeSocket();
            sockets.push(socket);
            return socket;
        }, "token");
        connection.open();
    });

    afterEach(() => {
        connection.close();
        vi.useRealTimers();
    });

    function socketAt(index: number): FakeSocket {
        const socket: FakeSocket | undefined = sockets[index];
        if (socket === undefined)
            throw new Error(`Socket ${index} was never opened`);
        return socket;
    }

    function enter(): FakeSocket {
        const socket: FakeSocket = socketAt(0);
        socket.finishOpening();
        socket.deliver(SampleTable.welcome([SampleTable.logLine(1), SampleTable.logLine(2)], false));
        return socket;
    }

    function logSequences(): number[] {
        const lines: readonly LogLine[] = connection.getState().content?.logLines ?? [];
        return lines.map((line: LogLine) => line.sequence);
    }

    test("signs in with its first message", () => {
        socketAt(0).finishOpening();

        expect(socketAt(0).sentMessages).toEqual([{ type: "sign_in", session_token: "token", known_log: null }]);
    });

    test("shows the room it was welcomed to", () => {
        enter();

        expect(connection.getState().status).toBe("open");
        expect(connection.getState().content?.room.name).toBe("Sample room");
        expect(logSequences()).toEqual([1, 2]);
    });

    test("adds log lines that continue what it knows", () => {
        const socket: FakeSocket = enter();

        socket.deliver({
            type: "log_changed",
            log: { version: 1, is_continued: true, next_sequence: 4, lines: [SampleTable.logLine(3)] },
        });

        expect(logSequences()).toEqual([1, 2, 3]);
    });

    test("replaces the log when it was rewritten", () => {
        const socket: FakeSocket = enter();

        socket.deliver({
            type: "log_changed",
            log: { version: 2, is_continued: false, next_sequence: 2, lines: [SampleTable.logLine(1)] },
        });

        expect(logSequences()).toEqual([1]);
    });

    test("reconnects and asks only for what it missed", () => {
        enter().drop();
        expect(connection.getState().status).toBe("reconnecting");
        expect(connection.getState().content).not.toBeNull();

        vi.advanceTimersByTime(1000);
        socketAt(1).finishOpening();
        expect(socketAt(1).sentMessages).toEqual([
            { type: "sign_in", session_token: "token", known_log: { version: 1, next_sequence: 3 } },
        ]);

        socketAt(1).deliver(SampleTable.welcome([SampleTable.logLine(3)], true));
        expect(connection.getState().status).toBe("open");
        expect(logSequences()).toEqual([1, 2, 3]);
    });

    test("waits longer after every failed attempt", () => {
        socketAt(0).drop();
        vi.advanceTimersByTime(1000);
        socketAt(1).drop();
        vi.advanceTimersByTime(1000);
        expect(sockets.length).toBe(2);

        vi.advanceTimersByTime(1000);
        expect(sockets.length).toBe(3);
    });

    test("shows one pointer per person and lets it fade", () => {
        const socket: FakeSocket = enter();
        for (const xInFeet of [10, 20])
            socket.deliver({
                type: "pointed",
                shared_pointer: {
                    user_id: 5,
                    username: "someone else",
                    pointer: { ping: { point: { x_in_feet: xInFeet, y_in_feet: 0 } } },
                },
            });

        const shownPointers: readonly ShownPointer[] = connection.sharedPointers.getState();
        expect(shownPointers.length).toBe(1);
        expect(shownPointers[0]?.sharedPointer.pointer).toEqual({ ping: { point: { x_in_feet: 20, y_in_feet: 0 } } });

        vi.advanceTimersByTime(5000);
        expect(connection.sharedPointers.getState()).toEqual([]);
    });

    test("replaces the whole drawing after an undo", () => {
        const socket: FakeSocket = enter();
        socket.deliver({ type: "strokes_replaced", strokes: [] });
        expect(connection.getState().content?.strokes).toEqual([]);
    });

    test("answers each request with its own result", async () => {
        const socket: FakeSocket = enter();
        const start: Promise<boolean> = connection.request("start_battle");
        const clear: Promise<boolean> = connection.request("clear_strokes");

        socket.deliver({ type: "request_rejected", request_id: 2, message: "Only the DM can do that" });
        socket.deliver({ type: "request_accepted", request_id: 1 });

        expect(await start).toBe(true);
        expect(await clear).toBe(false);
        expect(connection.getState().problem).toBe("Only the DM can do that");
    });

    test("gives up on pending requests when the connection is lost", async () => {
        const socket: FakeSocket = enter();
        const start: Promise<boolean> = connection.request("start_battle");

        socket.drop();

        expect(await start).toBe(false);
    });

    test("does not reconnect to a room that refused it", () => {
        socketAt(0).finishOpening();
        socketAt(0).deliver({ type: "refused", message: "You are not in this room" });
        vi.advanceTimersByTime(60000);

        expect(connection.getState().status).toBe("refused");
        expect(connection.getState().refusal).toBe("You are not in this room");
        expect(sockets.length).toBe(1);
    });

    test("stays closed after it is closed on purpose", () => {
        const socket: FakeSocket = enter();
        connection.close();
        socket.drop();
        vi.advanceTimersByTime(60000);

        expect(sockets.length).toBe(1);
    });
});
