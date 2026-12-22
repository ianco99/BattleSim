import type { TurnSlot } from "../../protocol/generated/TurnSlot";

export class TurnOrderDraft {
    public readonly slots: readonly (readonly number[])[];

    public constructor(slots: readonly (readonly number[])[]) {
        this.slots = slots;
    }

    public withSlotMovedUp(slotIndex: number): TurnOrderDraft {
        const slots: (readonly number[])[] = [...this.slots];
        const [movedSlot]: (readonly number[])[] = slots.splice(slotIndex, 1);
        if (movedSlot !== undefined)
            slots.splice(slotIndex - 1, 0, movedSlot);
        return new TurnOrderDraft(slots);
    }

    public withSlotJoinedToPrevious(slotIndex: number): TurnOrderDraft {
        const slots: (readonly number[])[] = [...this.slots];
        const [joiningSlot]: (readonly number[])[] = slots.splice(slotIndex, 1);
        const previousSlot: readonly number[] = slots[slotIndex - 1] ?? [];
        slots[slotIndex - 1] = [...previousSlot, ...(joiningSlot ?? [])];
        return new TurnOrderDraft(slots);
    }

    public withSlotSplit(slotIndex: number): TurnOrderDraft {
        const slots: (readonly number[])[] = [];
        this.slots.forEach((slot: readonly number[], index: number): void => {
            if (index !== slotIndex) {
                slots.push(slot);
                return;
            }
            for (const combatantID of slot)
                slots.push([combatantID]);
        });
        return new TurnOrderDraft(slots);
    }

    public toTurnSlots(): TurnSlot[] {
        const turnSlots: TurnSlot[] = [];
        for (const slot of this.slots)
            turnSlots.push({ combatant_ids: [...slot] });
        return turnSlots;
    }
}
