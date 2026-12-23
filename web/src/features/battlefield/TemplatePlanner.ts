import type { AreaPlacement } from "../../protocol/generated/AreaPlacement";
import type { AreaShape } from "../../protocol/generated/AreaShape";
import type { OccupiedSpace } from "../../protocol/generated/OccupiedSpace";
import type { Position } from "../../protocol/generated/Position";
import type { TemplateTool } from "../room/TableTool";
import { AreaOutline } from "./AreaOutline";
import { BattlefieldGeometry } from "./BattlefieldGeometry";
import type { MapVector } from "./MapVector";

export type TemplateKind = "sphere" | "square" | "cone" | "line" | "aura";

export class TemplatePlanner {
    public static readonly kinds: readonly TemplateKind[] = ["sphere", "square", "cone", "line", "aura"];
    public static readonly smallestSizeInFeet: number = 5;
    public static readonly largestSizeInFeet: number = 300;
    private static readonly usualLineWidthInFeet: number = 5;

    public static kindOf(shape: AreaShape): TemplateKind {
        if ("sphere" in shape)
            return "sphere";
        if ("square" in shape)
            return "square";
        if ("cone" in shape)
            return "cone";
        return "emanation" in shape ? "aura" : "line";
    }

    public static sizeOf(shape: AreaShape): number {
        if ("sphere" in shape)
            return shape.sphere.radius_in_feet;
        if ("square" in shape)
            return shape.square.side_in_feet;
        if ("cone" in shape)
            return shape.cone.length_in_feet;
        if ("emanation" in shape)
            return shape.emanation.radius_in_feet;
        if ("cube" in shape)
            return shape.cube.side_in_feet;
        return "line" in shape ? shape.line.length_in_feet : shape.wall.length_in_feet;
    }

    public static lineWidthOf(shape: AreaShape): number {
        return "line" in shape ? shape.line.width_in_feet : TemplatePlanner.usualLineWidthInFeet;
    }

    public static createShape(kind: TemplateKind, sizeInFeet: number, lineWidthInFeet: number): AreaShape {
        switch (kind) {
            case "sphere":
                return { sphere: { radius_in_feet: sizeInFeet } };
            case "square":
                return { square: { side_in_feet: sizeInFeet } };
            case "cone":
                return { cone: { length_in_feet: sizeInFeet } };
            case "line":
                return { line: { length_in_feet: sizeInFeet, width_in_feet: lineWidthInFeet } };
            case "aura":
                return { emanation: { radius_in_feet: sizeInFeet } };
        }
    }

    public static labelOf(kind: TemplateKind): string {
        const labelByKind: Record<TemplateKind, string> = {
            sphere: "Circle",
            square: "Square",
            cone: "Cone",
            line: "Line",
            aura: "Around a creature",
        };
        return labelByKind[kind];
    }

    public static labelOfSize(kind: TemplateKind): string {
        if (kind === "sphere" || kind === "aura")
            return "Radius (ft)";
        return kind === "square" ? "Side (ft)" : "Length (ft)";
    }

    public static describe(tool: TemplateTool): string {
        if (tool.placement !== null)
            return "Click again to place it somewhere else.";
        if (TemplatePlanner.isWaitingForSource(tool))
            return "Click where it starts, on a creature or an empty space.";
        if (AreaOutline.hasDirection(tool.shape))
            return "Click which way it goes.";
        return "emanation" in tool.shape ? "Click the creature it surrounds." : "Click where its center goes.";
    }

    public static isWaitingForSource(tool: TemplateTool): boolean {
        return AreaOutline.hasDirection(tool.shape) && tool.sourceSpace === null;
    }

    public static placementAt(
        tool: TemplateTool,
        geometry: BattlefieldGeometry,
        point: MapVector,
        spaceUnderPoint: OccupiedSpace,
    ): AreaPlacement | null {
        if ("emanation" in tool.shape)
            return { around_source: { source_space: spaceUnderPoint } };
        if (!AreaOutline.hasDirection(tool.shape))
            return { at_point: { center: geometry.areaPointAt(point) } };
        const sourceSpace: OccupiedSpace | null = tool.sourceSpace;
        const isInsideSource: boolean =
            sourceSpace !== null && geometry.isInsideSpace(point, sourceSpace.position, sourceSpace.side_in_feet);
        if (sourceSpace === null || isInsideSource)
            return null;
        const toward: Position = geometry.spaceAt(point, BattlefieldGeometry.cellSizeInFeet);
        return { from_source: { source_space: sourceSpace, toward } };
    }
}
