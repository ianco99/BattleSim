import type { ActionCost } from "../../protocol/generated/ActionCost";
import type { TurnView } from "../../protocol/generated/TurnView";

export class ActionPrice {
    private readonly cost: ActionCost | null;

    public constructor(cost: ActionCost | null) {
        this.cost = cost;
    }

    public get description(): string {
        if (this.cost === null)
            return "free";
        return this.cost === "action" ? "action" : "bonus action";
    }

    public canBePaidIn(turn: TurnView | null): boolean {
        if (turn === null || this.cost === null)
            return true;
        return this.cost === "action" ? !turn.has_used_action : !turn.has_used_bonus_action;
    }
}
