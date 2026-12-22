import type { ActionAim } from "../../protocol/generated/ActionAim";
import type { AreaShape } from "../../protocol/generated/AreaShape";
import type { AimTool, MoveTool } from "../room/TableTool";
import { AreaOutline } from "./AreaOutline";
import { BattlefieldGeometry } from "./BattlefieldGeometry";
import type { MapVector } from "./MapVector";

export class AimPlanner {
    public static isAimedAtCreatures(tool: AimTool): boolean {
        return typeof tool.targeting === "object" && "creatures" in tool.targeting;
    }

    public static describe(tool: MoveTool | AimTool): string {
        if (tool.kind === "move")
            return "Click where to go. Shift-click adds a corner to the path.";
        if (!AimPlanner.isAimedAtCreatures(tool))
            return `${tool.name}: click where to aim it.`;
        if (tool.maximumCount > 1)
            return `${tool.name}: click up to ${tool.maximumCount} targets.`;
        return `${tool.name}: click its target.`;
    }

    public static aimAt(tool: AimTool, geometry: BattlefieldGeometry, point: MapVector): ActionAim | null {
        if (tool.targeting === "self")
            return "oneself";
        if ("creatures" in tool.targeting)
            return null;

        const shape: AreaShape = tool.targeting.area.shape;
        if (!AreaOutline.startsAtItsUser(shape))
            return { point: { center: geometry.areaPointAt(point) } };
        if (!AreaOutline.hasDirection(shape))
            return "oneself";
        return { direction: { toward: geometry.spaceAt(point, BattlefieldGeometry.cellSizeInFeet) } };
    }
}
