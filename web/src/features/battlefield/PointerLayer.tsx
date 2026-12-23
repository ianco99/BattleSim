import type { ReactElement } from "react";
import type { SharedPointer } from "../../protocol/generated/SharedPointer";
import type { StrokePoint } from "../../protocol/generated/StrokePoint";
import type { ShownPointer } from "../../services/SharedPointerStore";
import { useStore } from "../../services/useStore";
import { useRoom, type OpenRoom } from "../room/RoomContext";
import type { BattlefieldGeometry } from "./BattlefieldGeometry";
import { MapVector } from "./MapVector";
import { MeasureLayer } from "./MeasureLayer";

export interface PointerLayerProperties {
    geometry: BattlefieldGeometry;
}

const pingRadiusInFeet: number = 3.5;

export function PointerLayer(properties: PointerLayerProperties): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const shownPointers: readonly ShownPointer[] = useStore(connection.sharedPointers);

    return (
        <g pointerEvents="none">
            {shownPointers.map((shownPointer: ShownPointer) => {
                const sharedPointer: SharedPointer = shownPointer.sharedPointer;
                if ("ping" in sharedPointer.pointer) {
                    const point: StrokePoint = sharedPointer.pointer.ping.point;
                    return (
                        <g key={shownPointer.pointerID} className="ping">
                            <circle cx={point.x_in_feet} cy={point.y_in_feet} r={pingRadiusInFeet} />
                            <text x={point.x_in_feet} y={point.y_in_feet - pingRadiusInFeet - 0.8}>
                                {sharedPointer.username}
                            </text>
                        </g>
                    );
                }
                if (sharedPointer.user_id === model.userID)
                    return null;
                return (
                    <MeasureLayer
                        key={shownPointer.pointerID}
                        corners={sharedPointer.pointer.ruler.points.map(
                            (point: StrokePoint) => new MapVector(point.x_in_feet, point.y_in_feet),
                        )}
                        geometry={properties.geometry}
                        ownerName={sharedPointer.username}
                    />
                );
            })}
        </g>
    );
}
