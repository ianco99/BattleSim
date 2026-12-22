import type { BattlefieldSettings } from "../../protocol/generated/BattlefieldSettings";
import type { MapPlacement } from "../../protocol/generated/MapPlacement";
import { BattlefieldGeometry } from "./BattlefieldGeometry";
import { MapVector } from "./MapVector";

export class MapCalibration {
    private readonly placement: MapPlacement;

    public constructor(placement: MapPlacement) {
        this.placement = placement;
    }

    public static covering(
        imageID: string,
        imageWidthInPixels: number,
        imageHeightInPixels: number,
        geometry: BattlefieldGeometry,
    ): MapPlacement {
        return {
            image_id: imageID,
            left_in_feet: 0,
            top_in_feet: 0,
            width_in_feet: geometry.widthInFeet,
            height_in_feet: (geometry.widthInFeet * imageHeightInPixels) / imageWidthInPixels,
        };
    }

    public fitBox(firstCorner: MapVector, secondCorner: MapVector, squareCount: number): MapPlacement {
        const left: number = Math.min(firstCorner.x, secondCorner.x);
        const top: number = Math.min(firstCorner.y, secondCorner.y);
        const boxWidth: number = Math.abs(secondCorner.x - firstCorner.x);
        const scale: number = (squareCount * BattlefieldGeometry.cellSizeInFeet) / boxWidth;
        const boxLeftAfterScaling: number = this.placement.left_in_feet + (left - this.placement.left_in_feet) * scale;
        const boxTopAfterScaling: number = this.placement.top_in_feet + (top - this.placement.top_in_feet) * scale;
        return {
            ...this.placement,
            left_in_feet: this.placement.left_in_feet + MapCalibration.offsetToGrid(boxLeftAfterScaling),
            top_in_feet: this.placement.top_in_feet + MapCalibration.offsetToGrid(boxTopAfterScaling),
            width_in_feet: this.placement.width_in_feet * scale,
            height_in_feet: this.placement.height_in_feet * scale,
        };
    }

    public battlefieldInside(isGrid: boolean): BattlefieldSettings {
        const right: number = this.placement.left_in_feet + this.placement.width_in_feet;
        const bottom: number = this.placement.top_in_feet + this.placement.height_in_feet;
        if (!isGrid)
            return { sketch: { width_in_feet: Math.floor(right), height_in_feet: Math.floor(bottom) } };
        return {
            grid: {
                columns: MapCalibration.wholeSquaresIn(right),
                rows: MapCalibration.wholeSquaresIn(bottom),
            },
        };
    }

    private static wholeSquaresIn(lengthInFeet: number): number {
        const smallestError: number = 0.01;
        return Math.floor(lengthInFeet / BattlefieldGeometry.cellSizeInFeet + smallestError);
    }

    private static offsetToGrid(value: number): number {
        const cellSize: number = BattlefieldGeometry.cellSizeInFeet;
        return Math.round(value / cellSize) * cellSize - value;
    }
}
