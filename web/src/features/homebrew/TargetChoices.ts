import type { ActionTargeting } from "../../protocol/generated/ActionTargeting";
import type { AreaShape } from "../../protocol/generated/AreaShape";

export type TargetName =
    | "itself"
    | "one creature"
    | "several creatures"
    | "cone"
    | "line"
    | "cube"
    | "sphere at a point"
    | "square at a point"
    | "wall"
    | "everyone near it"
    | "a free space to teleport to";

export class TargetChoices {
    private static readonly usualLineWidth: number = 5;
    private static readonly usualCreatureCount: number = 3;

    public static readonly names: readonly TargetName[] = [
        "itself",
        "one creature",
        "several creatures",
        "cone",
        "line",
        "cube",
        "sphere at a point",
        "square at a point",
        "wall",
        "everyone near it",
        "a free space to teleport to",
    ];

    public static nameOf(targeting: ActionTargeting): TargetName {
        if (targeting === "self")
            return "itself";
        if (targeting === "space")
            return "a free space to teleport to";
        if ("creatures" in targeting)
            return targeting.creatures.count === 1 ? "one creature" : "several creatures";
        const shape: AreaShape = targeting.area.shape;
        if ("cone" in shape)
            return "cone";
        if ("line" in shape)
            return "line";
        if ("cube" in shape)
            return "cube";
        if ("sphere" in shape)
            return "sphere at a point";
        if ("square" in shape)
            return "square at a point";
        return "wall" in shape ? "wall" : "everyone near it";
    }

    public static needsRange(targetName: TargetName): boolean {
        return (
            targetName === "one creature" ||
            targetName === "several creatures" ||
            targetName === "sphere at a point" ||
            targetName === "square at a point" ||
            targetName === "wall" ||
            targetName === "a free space to teleport to"
        );
    }

    public static sizeOf(targeting: ActionTargeting): number | null {
        if (typeof targeting === "string" || "creatures" in targeting)
            return null;
        const shape: AreaShape = targeting.area.shape;
        if ("cone" in shape)
            return shape.cone.length_in_feet;
        if ("line" in shape)
            return shape.line.length_in_feet;
        if ("cube" in shape)
            return shape.cube.side_in_feet;
        if ("sphere" in shape)
            return shape.sphere.radius_in_feet;
        if ("square" in shape)
            return shape.square.side_in_feet;
        return "wall" in shape ? shape.wall.length_in_feet : shape.emanation.radius_in_feet;
    }

    public static create(targetName: TargetName, size: number, isSparingAllies: boolean): ActionTargeting {
        if (targetName === "itself")
            return "self";
        if (targetName === "a free space to teleport to")
            return "space";
        if (targetName === "one creature" || targetName === "several creatures")
            return {
                creatures: {
                    count: targetName === "one creature" ? 1 : TargetChoices.usualCreatureCount,
                    can_repeat_targets: false,
                    is_sight_required: true,
                    creature_type: null,
                },
            };
        return {
            area: { shape: TargetChoices.createShape(targetName, size), is_sparing_allies: isSparingAllies },
        };
    }

    private static createShape(targetName: TargetName, size: number): AreaShape {
        if (targetName === "cone")
            return { cone: { length_in_feet: size } };
        if (targetName === "line")
            return { line: { length_in_feet: size, width_in_feet: TargetChoices.usualLineWidth } };
        if (targetName === "cube")
            return { cube: { side_in_feet: size } };
        if (targetName === "sphere at a point")
            return { sphere: { radius_in_feet: size } };
        if (targetName === "square at a point")
            return { square: { side_in_feet: size } };
        if (targetName === "wall")
            return { wall: { length_in_feet: size, width_in_feet: TargetChoices.usualLineWidth } };
        return { emanation: { radius_in_feet: size } };
    }
}
