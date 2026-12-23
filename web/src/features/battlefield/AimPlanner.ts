import type { ActionAim } from "../../protocol/generated/ActionAim";
import type { AreaShape } from "../../protocol/generated/AreaShape";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { OccupiedSpace } from "../../protocol/generated/OccupiedSpace";
import type { Position } from "../../protocol/generated/Position";
import type { AimTool, MoveTool } from "../room/TableTool";
import { AreaOutline } from "./AreaOutline";
import { BattlefieldGeometry } from "./BattlefieldGeometry";
import type { MapVector } from "./MapVector";

export class AimPlanner {
    public static isAimedAtCreatures(tool: AimTool): boolean {
        return typeof tool.targeting === "object" && "creatures" in tool.targeting;
    }

    public static isWaitingForWallStart(tool: AimTool): boolean {
        return AimPlanner.isAimedAlongWall(tool) && tool.wallStart === null;
    }

    public static describe(tool: MoveTool | AimTool): string {
        if (tool.kind === "move")
            return "Click where to go. Shift-click adds a corner to the path.";
        if (AimPlanner.isAimedAlongWall(tool))
            return tool.wallStart === null
                ? `${tool.name}: click where the wall starts.`
                : `${tool.name}: click which way the wall goes.`;
        if (tool.targeting === "space")
            return `${tool.name}: click the free space to appear in.`;
        if (AimPlanner.isAroundItsUser(tool))
            return `${tool.name}: click the battlefield to use it.`;
        if (!AimPlanner.isAimedAtCreatures(tool))
            return `${tool.name}: click where to aim it.`;
        if (tool.maximumCount > 1)
            return `${tool.name}: click up to ${tool.maximumCount} targets.`;
        return `${tool.name}: click its target.`;
    }

    public static aimAt(
        tool: AimTool,
        geometry: BattlefieldGeometry,
        point: MapVector,
        ownSpaceSideInFeet: number,
    ): ActionAim | null {
        if (tool.targeting === "self")
            return "oneself";
        if (tool.targeting === "space")
            return { space: { position: geometry.spaceAt(point, ownSpaceSideInFeet) } };
        if ("creatures" in tool.targeting)
            return null;

        const shape: AreaShape = tool.targeting.area.shape;
        const space: Position = geometry.spaceAt(point, BattlefieldGeometry.cellSizeInFeet);
        if ("wall" in shape)
            return tool.wallStart === null || BattlefieldGeometry.isSamePosition(tool.wallStart, space)
                ? null
                : { wall: { start: tool.wallStart, toward: space } };
        if (!AreaOutline.startsAtItsUser(shape))
            return { point: { center: geometry.areaPointAt(point) } };
        if (!AreaOutline.hasDirection(shape))
            return "oneself";
        return { direction: { toward: space } };
    }

    public static outlineFor(
        tool: AimTool,
        combatant: CombatantView,
        geometry: BattlefieldGeometry,
        pointer: MapVector | null,
    ): string | null {
        if (tool.targeting === "space")
            return pointer === null
                ? null
                : AreaOutline.ofSpace(
                      {
                          position: geometry.spaceAt(pointer, combatant.space_side_in_feet),
                          side_in_feet: combatant.space_side_in_feet,
                      },
                      geometry,
                  );
        if (typeof tool.targeting !== "object" || !("area" in tool.targeting))
            return null;

        const shape: AreaShape = tool.targeting.area.shape;
        const outline: AreaOutline = new AreaOutline(shape, geometry);
        const space: OccupiedSpace = { position: combatant.position, side_in_feet: combatant.space_side_in_feet };
        if ("emanation" in shape)
            return outline.around(space);
        if (pointer === null)
            return null;

        const aimedSpace: Position = geometry.spaceAt(pointer, BattlefieldGeometry.cellSizeInFeet);
        const aimedPoint: MapVector = geometry.middleOf(aimedSpace, BattlefieldGeometry.cellSizeInFeet);
        if (AreaOutline.hasDirection(shape))
            return outline.from(space, aimedPoint);
        if ("wall" in shape)
            return outline.alongWall(tool.wallStart ?? aimedSpace, aimedPoint);
        return outline.at(geometry.areaPointAt(pointer));
    }

    private static isAroundItsUser(tool: AimTool): boolean {
        return (
            typeof tool.targeting === "object" && "area" in tool.targeting && "emanation" in tool.targeting.area.shape
        );
    }

    private static isAimedAlongWall(tool: AimTool): boolean {
        return typeof tool.targeting === "object" && "area" in tool.targeting && "wall" in tool.targeting.area.shape;
    }
}
