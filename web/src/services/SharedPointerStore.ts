import type { SharedPointer } from "../protocol/generated/SharedPointer";
import { Store } from "./Store";

export interface ShownPointer {
    pointerID: number;
    sharedPointer: SharedPointer;
}

export class SharedPointerStore extends Store<readonly ShownPointer[]> {
    private static readonly pingDurationInMilliseconds: number = 4000;
    private static readonly rulerDurationInMilliseconds: number = 8000;

    private readonly timersByPointerID: Map<number, ReturnType<typeof setTimeout>> = new Map<
        number,
        ReturnType<typeof setTimeout>
    >();
    private nextPointerID: number = 1;

    public constructor() {
        super([]);
    }

    public show(sharedPointer: SharedPointer): void {
        const pointerID: number = this.nextPointerID;
        this.nextPointerID += 1;
        for (const shownPointer of this.getState()) {
            if (shownPointer.sharedPointer.user_id === sharedPointer.user_id)
                this.remove(shownPointer.pointerID);
        }
        this.setState([...this.getState(), { pointerID, sharedPointer }]);
        const durationInMilliseconds: number =
            "ping" in sharedPointer.pointer
                ? SharedPointerStore.pingDurationInMilliseconds
                : SharedPointerStore.rulerDurationInMilliseconds;
        this.timersByPointerID.set(
            pointerID,
            setTimeout((): void => this.remove(pointerID), durationInMilliseconds),
        );
    }

    public clear(): void {
        for (const timer of this.timersByPointerID.values())
            clearTimeout(timer);
        this.timersByPointerID.clear();
        this.setState([]);
    }

    private remove(pointerID: number): void {
        clearTimeout(this.timersByPointerID.get(pointerID));
        this.timersByPointerID.delete(pointerID);
        this.setState(this.getState().filter((shownPointer: ShownPointer) => shownPointer.pointerID !== pointerID));
    }
}
