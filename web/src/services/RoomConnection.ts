import type { ClientMessage } from "../protocol/generated/ClientMessage";
import type { CombatantSheet } from "../protocol/generated/CombatantSheet";
import type { DungeonMasterCommand } from "../protocol/generated/DungeonMasterCommand";
import type { KnownLog } from "../protocol/generated/KnownLog";
import type { LogLine } from "../protocol/generated/LogLine";
import type { LogView } from "../protocol/generated/LogView";
import type { Pointer } from "../protocol/generated/Pointer";
import type { Preview } from "../protocol/generated/Preview";
import type { PreviewRequest } from "../protocol/generated/PreviewRequest";
import type { RoomMember } from "../protocol/generated/RoomMember";
import type { RoomView } from "../protocol/generated/RoomView";
import type { ServerMessage } from "../protocol/generated/ServerMessage";
import type { Stroke } from "../protocol/generated/Stroke";
import type { TableRequest } from "../protocol/generated/TableRequest";
import type { TableView } from "../protocol/generated/TableView";
import type { LiveSocket } from "./LiveSocket";
import { SharedPointerStore } from "./SharedPointerStore";
import { Store } from "./Store";

export type RoomConnectionStatus = "connecting" | "open" | "reconnecting" | "refused";

export interface RoomContent {
    member: RoomMember;
    room: RoomView;
    table: TableView;
    sheets: readonly CombatantSheet[];
    logLines: readonly LogLine[];
    strokes: readonly Stroke[];
}

export interface RoomConnectionState {
    status: RoomConnectionStatus;
    refusal: string | null;
    problem: string | null;
    content: RoomContent | null;
}

export class RoomConnection extends Store<RoomConnectionState> {
    private static readonly shortestRetryDelayInMilliseconds: number = 1000;
    private static readonly longestRetryDelayInMilliseconds: number = 15000;
    private static readonly openSocketState: number = 1;

    public readonly sharedPointers: SharedPointerStore = new SharedPointerStore();
    private readonly createSocket: () => LiveSocket;
    private readonly sessionToken: string;
    private readonly requestAnswersByID: Map<number, (isAccepted: boolean) => void> = new Map<
        number,
        (isAccepted: boolean) => void
    >();
    private readonly previewAnswersByID: Map<number, (preview: Preview | null) => void> = new Map<
        number,
        (preview: Preview | null) => void
    >();
    private socket: LiveSocket | null = null;
    private knownLog: KnownLog | null = null;
    private nextRequestID: number = 1;
    private failedAttempts: number = 0;
    private retryTimer: ReturnType<typeof setTimeout> | null = null;

    public constructor(createSocket: () => LiveSocket, sessionToken: string) {
        super({ status: "connecting", refusal: null, problem: null, content: null });
        this.createSocket = createSocket;
        this.sessionToken = sessionToken;
    }

    public open(): void {
        if (this.socket !== null)
            return;

        const socket: LiveSocket = this.createSocket();
        this.socket = socket;
        socket.onopen = (): void => {
            this.sendMessage({ type: "sign_in", session_token: this.sessionToken, known_log: this.knownLog });
        };
        socket.onmessage = (event: MessageEvent<string>): void => {
            const message: ServerMessage = JSON.parse(event.data);
            this.receive(message);
        };
        socket.onclose = (): void => {
            if (this.socket === socket)
                this.handleLoss();
        };
    }

    public close(): void {
        if (this.retryTimer !== null)
            clearTimeout(this.retryTimer);
        this.retryTimer = null;
        const socket: LiveSocket | null = this.socket;
        this.socket = null;
        socket?.close();
        this.forgetPendingAnswers();
        this.sharedPointers.clear();
    }

    public request(request: TableRequest): Promise<boolean> {
        return new Promise<boolean>((resolve: (isAccepted: boolean) => void): void => {
            const requestID: number = this.takeRequestID();
            this.requestAnswersByID.set(requestID, resolve);
            if (!this.sendMessage({ type: "request", request_id: requestID, request })) {
                this.requestAnswersByID.delete(requestID);
                this.showProblem("The room is not connected right now");
                resolve(false);
            }
        });
    }

    public command(command: DungeonMasterCommand): Promise<boolean> {
        return this.request({ command_battle: { command } });
    }

    public commandTogether(commands: DungeonMasterCommand[]): Promise<boolean> {
        return this.request({ command_battle_together: { commands, is_secret: false } });
    }

    public point(pointer: Pointer): void {
        this.sendMessage({ type: "point", pointer });
    }

    public preview(preview: PreviewRequest, isFree: boolean): Promise<Preview | null> {
        return new Promise<Preview | null>((resolve: (preview: Preview | null) => void): void => {
            const requestID: number = this.takeRequestID();
            this.previewAnswersByID.set(requestID, resolve);
            if (!this.sendMessage({ type: "preview", request_id: requestID, preview, is_free: isFree })) {
                this.previewAnswersByID.delete(requestID);
                resolve(null);
            }
        });
    }

    public showProblem(problem: string): void {
        this.setState({ ...this.getState(), problem });
    }

    public dismissProblem(): void {
        this.setState({ ...this.getState(), problem: null });
    }

    private receive(message: ServerMessage): void {
        switch (message.type) {
            case "welcome":
                this.failedAttempts = 0;
                this.setState({
                    status: "open",
                    refusal: null,
                    problem: null,
                    content: {
                        member: message.member,
                        room: message.room,
                        table: message.table,
                        sheets: message.sheets,
                        logLines: this.extendLog(message.log),
                        strokes: message.strokes,
                    },
                });
                break;
            case "table_changed":
                this.changeContent({ table: message.table });
                break;
            case "sheets_changed":
                this.changeContent({ sheets: message.sheets });
                break;
            case "log_changed":
                this.changeContent({ logLines: this.extendLog(message.log) });
                break;
            case "stroke_drawn":
                this.changeContent({ strokes: [...this.currentStrokes(), message.stroke] });
                break;
            case "strokes_erased":
                this.changeContent({
                    strokes: this.currentStrokes().filter(
                        (stroke: Stroke) => !message.stroke_ids.includes(stroke.stroke_id),
                    ),
                });
                break;
            case "strokes_replaced":
                this.changeContent({ strokes: message.strokes });
                break;
            case "pointed":
                this.sharedPointers.show(message.shared_pointer);
                break;
            case "request_accepted":
                this.answerRequest(message.request_id, true);
                break;
            case "request_rejected":
                this.showProblem(message.message);
                this.answerRequest(message.request_id, false);
                break;
            case "preview_ready":
                this.previewAnswersByID.get(message.request_id)?.(message.preview);
                this.previewAnswersByID.delete(message.request_id);
                break;
            case "refused":
                this.close();
                this.setState({ status: "refused", refusal: message.message, problem: null, content: null });
                break;
        }
    }

    private extendLog(log: LogView): readonly LogLine[] {
        this.knownLog = { version: log.version, next_sequence: log.next_sequence };
        const knownLines: readonly LogLine[] = this.getState().content?.logLines ?? [];
        return log.is_continued ? [...knownLines, ...log.lines] : log.lines;
    }

    private currentStrokes(): readonly Stroke[] {
        return this.getState().content?.strokes ?? [];
    }

    private changeContent(change: Partial<RoomContent>): void {
        const state: RoomConnectionState = this.getState();
        if (state.content !== null)
            this.setState({ ...state, content: { ...state.content, ...change } });
    }

    private answerRequest(requestID: number, isAccepted: boolean): void {
        this.requestAnswersByID.get(requestID)?.(isAccepted);
        this.requestAnswersByID.delete(requestID);
    }

    private handleLoss(): void {
        this.socket = null;
        this.forgetPendingAnswers();
        this.setState({ ...this.getState(), status: "reconnecting" });
        const delayInMilliseconds: number = Math.min(
            RoomConnection.shortestRetryDelayInMilliseconds * 2 ** this.failedAttempts,
            RoomConnection.longestRetryDelayInMilliseconds,
        );
        this.failedAttempts += 1;
        this.retryTimer = setTimeout((): void => this.open(), delayInMilliseconds);
    }

    private forgetPendingAnswers(): void {
        for (const answer of this.requestAnswersByID.values())
            answer(false);
        this.requestAnswersByID.clear();
        for (const answer of this.previewAnswersByID.values())
            answer(null);
        this.previewAnswersByID.clear();
    }

    private takeRequestID(): number {
        const requestID: number = this.nextRequestID;
        this.nextRequestID += 1;
        return requestID;
    }

    private sendMessage(message: ClientMessage): boolean {
        if (this.socket === null || this.socket.readyState !== RoomConnection.openSocketState)
            return false;
        this.socket.send(JSON.stringify(message));
        return true;
    }
}
