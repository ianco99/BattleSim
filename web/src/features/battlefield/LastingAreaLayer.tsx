import type { ReactElement } from "react";
import type { AreaView } from "../../protocol/generated/AreaView";
import { TableModel } from "../room/TableModel";
import { AreaOutline } from "./AreaOutline";
import type { BattlefieldGeometry } from "./BattlefieldGeometry";
import type { MapVector } from "./MapVector";

export interface LastingAreaLayerProperties {
    areas: readonly AreaView[];
    geometry: BattlefieldGeometry;
}

export function LastingAreaLayer(properties: LastingAreaLayerProperties): ReactElement {
    return (
        <g pointerEvents="none">
            {properties.areas.map((area: AreaView) => {
                const outline: AreaOutline = new AreaOutline(area.shape, properties.geometry);
                const labelPoint: MapVector = outline.labelPoint(area.placement);
                const sideClassName: string = area.side_id === null ? "" : TableModel.sideClassName(area.side_id);
                return (
                    <g key={area.id} className={`lasting-area ${sideClassName}`}>
                        <path d={outline.placed(area.placement)} />
                        <text x={labelPoint.x} y={labelPoint.y}>
                            {area.name}
                        </text>
                    </g>
                );
            })}
        </g>
    );
}
