import type { BattlefieldGeometry } from "./BattlefieldGeometry";
import { MapVector } from "./MapVector";

export interface RulerLeg {
    start: MapVector;
    end: MapVector;
    distanceInFeet: number;
}

export class RulerMeasurement {
    public readonly legs: readonly RulerLeg[];
    public readonly totalInFeet: number;

    public constructor(corners: readonly MapVector[], geometry: BattlefieldGeometry) {
        const legs: RulerLeg[] = [];
        let totalInFeet: number = 0;
        let previousCorner: MapVector | null = null;
        for (const corner of corners) {
            if (previousCorner !== null) {
                const distanceInFeet: number = geometry.distanceBetween(previousCorner, corner);
                legs.push({ start: previousCorner, end: corner, distanceInFeet });
                totalInFeet += distanceInFeet;
            }
            previousCorner = corner;
        }
        this.legs = legs;
        this.totalInFeet = totalInFeet;
    }

    public label(): string {
        const total: string = `${this.totalInFeet} ft`;
        if (this.legs.length < 2)
            return total;
        const distances: string[] = [];
        for (const leg of this.legs)
            distances.push(String(leg.distanceInFeet));
        return `${total} (${distances.join(" + ")})`;
    }
}
