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

    public middleOf(position: Position): MapVector {
        const halfCell: number = this.isGrid ? BattlefieldGeometry.cellSizeInFeet / 2 : 0;
        return new MapVector(position.x_in_feet + halfCell, position.y_in_feet + halfCell);
    }

    public spaceAt(point: MapVector): Position {
        if (!this.isGrid)
            return this.nearestFoot(point);

        const cellSize: number = BattlefieldGeometry.cellSizeInFeet;
        return {
            x_in_feet: BattlefieldGeometry.clamp(
                Math.floor(point.x / cellSize) * cellSize,
                this.widthInFeet - cellSize,
            ),
            y_in_feet: BattlefieldGeometry.clamp(
                Math.floor(point.y / cellSize) * cellSize,
                this.heightInFeet - cellSize,
            ),
        };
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
