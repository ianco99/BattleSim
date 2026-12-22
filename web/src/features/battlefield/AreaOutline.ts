import type { AreaShape } from "../../protocol/generated/AreaShape";
import { MapVector } from "./MapVector";

export class AreaOutline {
    private readonly shape: AreaShape;

    public constructor(shape: AreaShape) {
        this.shape = shape;
    }

    public static startsAtItsUser(shape: AreaShape): boolean {
        return AreaOutline.hasDirection(shape) || "emanation" in shape;
    }

    public static hasDirection(shape: AreaShape): boolean {
        return "cube" in shape || "cone" in shape || "line" in shape;
    }

    public pathFrom(origin: MapVector, aimedAt: MapVector, distanceToEdge: number): string {
        if ("sphere" in this.shape)
            return AreaOutline.circle(origin, this.shape.sphere.radius_in_feet);
        if ("emanation" in this.shape)
            return AreaOutline.circle(origin, this.shape.emanation.radius_in_feet + distanceToEdge);
        if ("square" in this.shape)
            return AreaOutline.square(origin, this.shape.square.side_in_feet);

        const direction: MapVector = aimedAt.minus(origin).direction();
        if ("cube" in this.shape)
            return AreaOutline.box(origin, direction, this.shape.cube.side_in_feet, this.shape.cube.side_in_feet);
        if ("cone" in this.shape)
            return AreaOutline.cone(origin, direction, this.shape.cone.length_in_feet);
        return AreaOutline.box(
            origin,
            direction,
            this.shape.line.length_in_feet,
            this.shape.line.width_in_feet,
        );
    }

    private static circle(center: MapVector, radius: number): string {
        const left: MapVector = center.minus(new MapVector(radius, 0));
        return (
            `M ${left.x} ${left.y} a ${radius} ${radius} 0 1 0 ${radius * 2} 0 ` +
            `a ${radius} ${radius} 0 1 0 ${-radius * 2} 0 Z`
        );
    }

    private static square(center: MapVector, side: number): string {
        const half: number = side / 2;
        return AreaOutline.polygon([
            center.plus(new MapVector(-half, -half)),
            center.plus(new MapVector(half, -half)),
            center.plus(new MapVector(half, half)),
            center.plus(new MapVector(-half, half)),
        ]);
    }

    private static box(origin: MapVector, direction: MapVector, length: number, width: number): string {
        const aside: MapVector = direction.perpendicular().times(width / 2);
        const end: MapVector = origin.plus(direction.times(length));
        return AreaOutline.polygon([origin.plus(aside), end.plus(aside), end.minus(aside), origin.minus(aside)]);
    }

    private static cone(origin: MapVector, direction: MapVector, length: number): string {
        const aside: MapVector = direction.perpendicular().times(length / 2);
        const end: MapVector = origin.plus(direction.times(length));
        return AreaOutline.polygon([origin, end.plus(aside), end.minus(aside)]);
    }

    private static polygon(corners: readonly MapVector[]): string {
        const points: string[] = [];
        for (const corner of corners)
            points.push(`${corner.x} ${corner.y}`);
        return `M ${points.join(" L ")} Z`;
    }
}
