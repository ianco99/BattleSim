import type { ReactElement } from "react";
import type { BattlefieldGeometry } from "./BattlefieldGeometry";
import type { MapVector } from "./MapVector";
import { RulerMeasurement, type RulerLeg } from "./RulerMeasurement";

export interface MeasureLayerProperties {
    corners: readonly MapVector[];
    geometry: BattlefieldGeometry;
    ownerName: string | null;
}

const labelDistanceInFeet: number = 2.2;

export function MeasureLayer(properties: MeasureLayerProperties): ReactElement | null {
    const measurement: RulerMeasurement = new RulerMeasurement(properties.corners, properties.geometry);
    const lastCorner: MapVector | undefined = properties.corners[properties.corners.length - 1];
    if (lastCorner === undefined)
        return null;

    const ownerPrefix: string = properties.ownerName === null ? "" : `${properties.ownerName}: `;

    return (
        <g className="ruler" pointerEvents="none">
            {measurement.legs.map((leg: RulerLeg, legIndex: number) => (
                <line key={legIndex} x1={leg.start.x} y1={leg.start.y} x2={leg.end.x} y2={leg.end.y} />
            ))}
            {properties.corners.map((corner: MapVector, cornerIndex: number) => (
                <circle key={cornerIndex} cx={corner.x} cy={corner.y} r={0.6} />
            ))}
            <text x={lastCorner.x} y={lastCorner.y - labelDistanceInFeet}>
                {ownerPrefix}
                {measurement.label()}
            </text>
        </g>
    );
}
