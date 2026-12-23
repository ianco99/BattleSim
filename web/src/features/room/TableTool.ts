import type { MapVector } from "../battlefield/MapVector";
import type { ActionTargeting } from "../../protocol/generated/ActionTargeting";
import type { AreaPlacement } from "../../protocol/generated/AreaPlacement";
import type { AreaShape } from "../../protocol/generated/AreaShape";
import type { Maneuver } from "../../protocol/generated/Maneuver";
import type { OccupiedSpace } from "../../protocol/generated/OccupiedSpace";
import type { Position } from "../../protocol/generated/Position";
import type { StrokeKind } from "../../protocol/generated/StrokeKind";

export type AimedAction =
    | { kind: "attack"; attackIndex: number }
    | { kind: "special_action"; specialActionIndex: number }
    | { kind: "spell"; spellIndex: number; castingLevel: number }
    | { kind: "spell_repeat"; spellIndex: number }
    | { kind: "move_area"; areaID: number }
    | { kind: "help"; isBonusAction: boolean }
    | { kind: "stabilize" }
    | { kind: "maneuver"; maneuver: Maneuver }
    | { kind: "aggressive_move" }
    | { kind: "readied_attack" };

export interface MoveTool {
    kind: "move";
    combatantID: number;
    waypoints: readonly Position[];
    aggressiveTargetID: number | null;
    isReadied: boolean;
}

export interface AimTool {
    kind: "aim";
    combatantID: number;
    name: string;
    action: AimedAction;
    targeting: ActionTargeting;
    normalRangeInFeet: number;
    longestRangeInFeet: number;
    maximumCount: number;
    chosenTargetIDs: readonly number[];
    wallStart: Position | null;
}

export type AimRequest = Omit<AimTool, "kind" | "chosenTargetIDs" | "wallStart">;

export interface DrawTool {
    kind: "draw";
    strokeKind: StrokeKind;
    color: string;
    widthInFeet: number;
    isFilled: boolean;
}

export interface MeasureTool {
    kind: "measure";
    corners: readonly MapVector[];
    isFinished: boolean;
}

export interface TemplateTool {
    kind: "template";
    shape: AreaShape;
    sourceSpace: OccupiedSpace | null;
    placement: AreaPlacement | null;
}

export type TableTool =
    | { kind: "select" }
    | MeasureTool
    | TemplateTool
    | MoveTool
    | AimTool
    | DrawTool
    | { kind: "ping" }
    | { kind: "erase" }
    | { kind: "calibrate" };
