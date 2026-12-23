import type { BattlefieldSettings } from "../../protocol/generated/BattlefieldSettings";
import type { Position } from "../../protocol/generated/Position";
import { MapVector } from "./MapVector";

export class BattlefieldGeometry {
    public static readonly cellSizeInFeet: number = 5;

    public readonly isGrid: boolean;
    public readonly widthInFeet: number;
    public readonly heightInFeet: number;

    public constructor(battlefield: BattlefieldSettings) {
        if ("grid" in battlefield) {
            this.isGrid = true;
            this.widthInFeet = battlefield.grid.columns * BattlefieldGeometry.cellSizeInFeet;
            this.heightInFeet = battlefield.grid.rows * BattlefieldGeometry.cellSizeInFeet;
        } else {
            this.isGrid = false;
            this.widthInFeet = battlefield.sketch.width_in_feet;
            this.heightInFeet = battlefield.sketch.height_in_feet;
        }
    }

    public middleOf(position: Position, spaceSideInFeet: number): MapVector {
        const halfSide: number = this.isGrid ? spaceSideInFeet / 2 : 0;
        return new MapVector(position.x_in_feet + halfSide, position.y_in_feet + halfSide);
    }

    public spaceAt(point: MapVector, spaceSideInFeet: number): Position {
        if (!this.isGrid)
            return this.nearestFoot(point);

        const cellSize: number = BattlefieldGeometry.cellSizeInFeet;
        const middleToFirstCell: number = (spaceSideInFeet - cellSize) / 2;
        return {
            x_in_feet: BattlefieldGeometry.clamp(
                Math.floor((point.x - middleToFirstCell) / cellSize) * cellSize,
                this.widthInFeet - spaceSideInFeet,
            ),
            y_in_feet: BattlefieldGeometry.clamp(
                Math.floor((point.y - middleToFirstCell) / cellSize) * cellSize,
                this.heightInFeet - spaceSideInFeet,
            ),
        };
    }

    public pointInSpaceNearestTo(target: MapVector, position: Position, spaceSideInFeet: number): MapVector {
        const cellSize: number = BattlefieldGeometry.cellSizeInFeet;
        const middle: MapVector = this.middleOf(position, spaceSideInFeet);
        const cellsPerSide: number = spaceSideInFeet / cellSize;
        let nearestPoint: MapVector = middle;
        let shortestDistance: number = Number.POSITIVE_INFINITY;
        for (let column: number = 0; column < cellsPerSide; column++) {
            for (let row: number = 0; row < cellsPerSide; row++) {
                const point: MapVector = middle.plus(
                    new MapVector(
                        (column - (cellsPerSide - 1) / 2) * cellSize,
                        (row - (cellsPerSide - 1) / 2) * cellSize,
                    ),
                );
                const distance: number = target.minus(point).length();
                if (distance < shortestDistance) {
                    nearestPoint = point;
                    shortestDistance = distance;
                }
            }
        }
        return nearestPoint;
    }

    public measuringPointAt(point: MapVector): MapVector {
        const space: Position = this.spaceAt(point, BattlefieldGeometry.cellSizeInFeet);
        return this.middleOf(space, BattlefieldGeometry.cellSizeInFeet);
    }

    public distanceBetween(start: MapVector, end: MapVector): number {
        const offset: MapVector = end.minus(start);
        const distance: number = this.isGrid
            ? Math.max(Math.abs(offset.x), Math.abs(offset.y))
            : offset.length();
        return Math.round(distance);
    }

    public isInsideSpace(point: MapVector, position: Position, spaceSideInFeet: number): boolean {
        const offset: MapVector = point.minus(this.middleOf(position, spaceSideInFeet));
        return this.isGrid
            ? Math.max(Math.abs(offset.x), Math.abs(offset.y)) < spaceSideInFeet / 2
            : offset.length() < spaceSideInFeet / 2;
    }

    public areaPointAt(point: MapVector): Position {
        if (!this.isGrid)
            return this.nearestFoot(point);

        const cellSize: number = BattlefieldGeometry.cellSizeInFeet;
        return {
            x_in_feet: BattlefieldGeometry.clamp(Math.round(point.x / cellSize) * cellSize, this.widthInFeet),
            y_in_feet: BattlefieldGeometry.clamp(Math.round(point.y / cellSize) * cellSize, this.heightInFeet),
        };
    }

    public contains(point: MapVector): boolean {
        return point.x >= 0 && point.y >= 0 && point.x <= this.widthInFeet && point.y <= this.heightInFeet;
    }

    public static isSamePosition(first: Position | null, second: Position | null): boolean {
        if (first === null || second === null)
            return first === second;
        return first.x_in_feet === second.x_in_feet && first.y_in_feet === second.y_in_feet;
    }

    private nearestFoot(point: MapVector): Position {
        return {
            x_in_feet: BattlefieldGeometry.clamp(Math.round(point.x), this.widthInFeet),
            y_in_feet: BattlefieldGeometry.clamp(Math.round(point.y), this.heightInFeet),
        };
    }

    private static clamp(value: number, maximum: number): number {
        return Math.min(Math.max(value, 0), maximum);
    }
}
