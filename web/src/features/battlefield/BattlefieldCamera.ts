import type { BattlefieldGeometry } from "./BattlefieldGeometry";
import { MapVector } from "./MapVector";

export class BattlefieldCamera {
    private static readonly marginInFeet: number = 5;
    private static readonly smallestWidthInFeet: number = 20;
    private static readonly largestOverviewFactor: number = 3;

    public readonly corner: MapVector;
    public readonly widthInFeet: number;
    public readonly heightInFeet: number;

    public constructor(corner: MapVector, widthInFeet: number, heightInFeet: number) {
        this.corner = corner;
        this.widthInFeet = widthInFeet;
        this.heightInFeet = heightInFeet;
    }

    public static showingAll(geometry: BattlefieldGeometry): BattlefieldCamera {
        const margin: number = BattlefieldCamera.marginInFeet;
        return new BattlefieldCamera(
            new MapVector(-margin, -margin),
            geometry.widthInFeet + margin * 2,
            geometry.heightInFeet + margin * 2,
        );
    }

    public viewBox(): string {
        return `${this.corner.x} ${this.corner.y} ${this.widthInFeet} ${this.heightInFeet}`;
    }

    public movedBy(offset: MapVector): BattlefieldCamera {
        return new BattlefieldCamera(this.corner.plus(offset), this.widthInFeet, this.heightInFeet);
    }

    public zoomedAt(point: MapVector, factor: number, geometry: BattlefieldGeometry): BattlefieldCamera {
        const nextWidth: number = this.widthInFeet * factor;
        const largestWidth: number = geometry.widthInFeet * BattlefieldCamera.largestOverviewFactor;
        if (nextWidth < BattlefieldCamera.smallestWidthInFeet || nextWidth > largestWidth)
            return this;
        return new BattlefieldCamera(
            point.plus(this.corner.minus(point).times(factor)),
            nextWidth,
            this.heightInFeet * factor,
        );
    }

    public middle(): MapVector {
        return this.corner.plus(new MapVector(this.widthInFeet / 2, this.heightInFeet / 2));
    }
}
