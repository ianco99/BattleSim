import type { OpenRoom } from "./RoomContext";

export class TableShortcuts {
    private static readonly inputTypesWithoutText: readonly string[] = ["button", "checkbox", "radio"];

    private readonly openRoom: OpenRoom;

    public constructor(openRoom: OpenRoom) {
        this.openRoom = openRoom;
    }

    public handle(event: KeyboardEvent): void {
        const isTyping: boolean = TableShortcuts.isForText(event.target);
        if (event.key === "Escape")
            this.stepBack(isTyping);
        if (isTyping || event.altKey)
            return;

        const key: string = event.key.toLowerCase();
        if (!event.ctrlKey && !event.metaKey) {
            this.pickTool(key);
        } else if (this.openRoom.model.isDungeonMaster && (key === "z" || key === "y")) {
            event.preventDefault();
            const isRedo: boolean = key === "y" || event.shiftKey;
            void this.openRoom.connection.request(isRedo ? "redo" : "undo");
        }
    }

    private stepBack(isTyping: boolean): void {
        const { toolStore }: OpenRoom = this.openRoom;
        if (toolStore.getState().tool.kind !== "select")
            toolStore.cancel();
        else if (!isTyping)
            toolStore.select(null);
    }

    private pickTool(key: string): void {
        const { toolStore, model }: OpenRoom = this.openRoom;
        if (key === "v")
            toolStore.cancel();
        else if (key === "m")
            toolStore.measure([]);
        else if (key === "t")
            toolStore.startTemplate();
        else if (key === "p")
            toolStore.use({ kind: "ping" });
        else if (key === "d" && model.isDungeonMaster)
            toolStore.draw({});
        else if (key === "x" && model.isDungeonMaster)
            toolStore.ignoreLimits(!toolStore.getState().isIgnoringLimits);
    }

    private static isForText(target: EventTarget | null): boolean {
        if (target instanceof HTMLInputElement)
            return !TableShortcuts.inputTypesWithoutText.includes(target.type);
        return target instanceof HTMLTextAreaElement || target instanceof HTMLSelectElement;
    }
}
