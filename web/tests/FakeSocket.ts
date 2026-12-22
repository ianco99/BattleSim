import type { ClientMessage } from "../src/protocol/generated/ClientMessage";
import type { ServerMessage } from "../src/protocol/generated/ServerMessage";
import type { LiveSocket } from "../src/services/LiveSocket";

export class FakeSocket implements LiveSocket {
    public readyState: number = 0;
    public onopen: ((event: Event) => void) | null = null;
    public onmessage: ((event: MessageEvent<string>) => void) | null = null;
    public onclose: ((event: CloseEvent) => void) | null = null;
    public readonly sentMessages: ClientMessage[] = [];

    public send(text: string): void {
        this.sentMessages.push(JSON.parse(text));
    }

    public close(): void {
        this.readyState = 3;
    }

    public finishOpening(): void {
        this.readyState = 1;
        this.onopen?.(new Event("open"));
    }

    public deliver(message: ServerMessage): void {
        this.onmessage?.(new MessageEvent<string>("message", { data: JSON.stringify(message) }));
    }

    public drop(): void {
        this.readyState = 3;
        this.onclose?.(new CloseEvent("close"));
    }
}
