import type { AreaPlacement } from "../../protocol/generated/AreaPlacement";
import type { AreaShape } from "../../protocol/generated/AreaShape";
import type { OccupiedSpace } from "../../protocol/generated/OccupiedSpace";
import type { Position } from "../../protocol/generated/Position";
import { BattlefieldGeometry } from "./BattlefieldGeometry";
import { MapVector } from "./MapVector";

export class AreaOutline {
    private static readonly labelMarginInFeet: number = 1.6;

    private readonly shape: AreaShape;
    private readonly geometry: BattlefieldGeometry;

    public constructor(shape: AreaShape, geometry: BattlefieldGeometry) {
        this.shape = shape;
        this.geometry = geometry;
    }

    public static ofSpace(space: OccupiedSpace, geometry: BattlefieldGeometry): string {
        const middle: MapVector = geometry.middleOf(space.position, space.side_in_feet);
        return geometry.isGrid
            ? AreaOutline.square(middle, space.side_in_feet)
            : AreaOutline.circle(middle, space.side_in_feet / 2);
    }

    public static startsAtItsUser(shape: AreaShape): boolean {
        return AreaOutline.hasDirection(shape) || "emanation" in shape;
    }

    public static hasDirection(shape: AreaShape): boolean {
        return "cube" in shape || "cone" in shape || "line" in shape;
    }

    public placed(placement: AreaPlacement): string {
        if ("at_point" in placement)
            return this.at(placement.at_point.center);
        if ("around_source" in placement)
            return this.around(placement.around_source.source_space);
        if ("along_wall" in placement)
            return this.alongWall(placement.along_wall.start, this.middleOfCell(placement.along_wall.toward));
        return this.from(placement.from_source.source_space, this.middleOfCell(placement.from_source.toward));
    }

    public at(center: Position): string {
        const middle: MapVector = new MapVector(center.x_in_feet, center.y_in_feet);
        if ("square" in this.shape)
            return AreaOutline.square(middle, this.shape.square.side_in_feet);
        return AreaOutline.circle(middle, this.reachInFeet());
    }

    public around(space: OccupiedSpace): string {
        const middle: MapVector = this.geometry.middleOf(space.position, space.side_in_feet);
        const reach: number = this.reachInFeet();
        if (this.geometry.isGrid)
            return AreaOutline.square(middle, space.side_in_feet + reach * 2);
        return AreaOutline.circle(middle, reach + (space.side_in_feet - BattlefieldGeometry.cellSizeInFeet) / 2);
    }

    public from(space: OccupiedSpace, aimedAt: MapVector): string {
        const origin: MapVector = this.geometry.pointInSpaceNearestTo(aimedAt, space.position, space.side_in_feet);
        const direction: MapVector = aimedAt.minus(origin).direction();
        if ("cone" in this.shape)
            return AreaOutline.cone(origin, direction, this.shape.cone.length_in_feet);
        return AreaOutline.box(origin, direction, this.reachInFeet(), this.widthInFeet());
    }

    public alongWall(start: Position, aimedAt: MapVector): string {
        const middle: MapVector = this.middleOfCell(start);
        const direction: MapVector = aimedAt.minus(middle).direction();
        const edge: MapVector = this.geometry.isGrid
            ? middle.minus(direction.times(BattlefieldGeometry.cellSizeInFeet / 2))
            : middle;
        return AreaOutline.box(edge, direction, this.reachInFeet(), this.widthInFeet());
    }

    public labelPoint(placement: AreaPlacement): MapVector {
        if ("at_point" in placement) {
            const center: Position = placement.at_point.center;
            const distanceToEdge: number = "square" in this.shape ? this.reachInFeet() / 2 : this.reachInFeet();
            return new MapVector(
                center.x_in_feet,
                center.y_in_feet - distanceToEdge + AreaOutline.labelMarginInFeet,
            );
        }
        if ("around_source" in placement) {
            const space: OccupiedSpace = placement.around_source.source_space;
            const middle: MapVector = this.geometry.middleOf(space.position, space.side_in_feet);
            const distanceToEdge: number = space.side_in_feet / 2 + this.reachInFeet();
            return middle.minus(new MapVector(0, distanceToEdge - AreaOutline.labelMarginInFeet));
        }
        if ("along_wall" in placement)
            return this.middleOfCell(placement.along_wall.start);
        const source: OccupiedSpace = placement.from_source.source_space;
        const origin: MapVector = this.geometry.middleOf(source.position, source.side_in_feet);
        const aimedAt: MapVector = this.middleOfCell(placement.from_source.toward);
        return origin.plus(aimedAt.minus(origin).direction().times(this.reachInFeet() / 2));
    }

    private middleOfCell(position: Position): MapVector {
        return this.geometry.middleOf(position, BattlefieldGeometry.cellSizeInFeet);
    }

    private reachInFeet(): number {
        if ("sphere" in this.shape)
            return this.shape.sphere.radius_in_feet;
        if ("emanation" in this.shape)
            return this.shape.emanation.radius_in_feet;
        if ("square" in this.shape)
            return this.shape.square.side_in_feet;
        if ("cube" in this.shape)
            return this.shape.cube.side_in_feet;
        if ("cone" in this.shape)
            return this.shape.cone.length_in_feet;
        return "line" in this.shape ? this.shape.line.length_in_feet : this.shape.wall.length_in_feet;
    }

    private widthInFeet(): number {
        if ("line" in this.shape)
            return this.shape.line.width_in_feet;
        return "wall" in this.shape ? this.shape.wall.width_in_feet : this.reachInFeet();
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
