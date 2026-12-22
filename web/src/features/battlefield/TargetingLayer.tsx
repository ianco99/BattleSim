import type { ReactElement } from "react";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { AimTool } from "../room/TableTool";
import { AreaOutline } from "./AreaOutline";
import { BattlefieldGeometry } from "./BattlefieldGeometry";
import { MapVector } from "./MapVector";

export interface TargetingLayerProperties {
    tool: AimTool;
    combatant: CombatantView;
    geometry: BattlefieldGeometry;
    pointer: MapVector | null;
}

export function TargetingLayer(properties: TargetingLayerProperties): ReactElement {
    const { tool, combatant, geometry, pointer }: TargetingLayerProperties = properties;
    const origin: MapVector = geometry.middleOf(combatant.position, combatant.space_side_in_feet);
    const distanceToEdge: number = (combatant.space_side_in_feet - BattlefieldGeometry.cellSizeInFeet) / 2;
    const ranges: number[] = [];
    if (tool.normalRangeInFeet > 0)
        ranges.push(tool.normalRangeInFeet);
    if (tool.longestRangeInFeet > tool.normalRangeInFeet)
        ranges.push(tool.longestRangeInFeet);

    let areaPath: string | null = null;
    if (typeof tool.targeting === "object" && "area" in tool.targeting) {
        const shape = tool.targeting.area.shape;
        const areaOutline: AreaOutline = new AreaOutline(shape);
        if (!AreaOutline.hasDirection(shape) && AreaOutline.startsAtItsUser(shape)) {
            areaPath = areaOutline.pathFrom(origin, origin, distanceToEdge);
        } else if (pointer !== null && AreaOutline.hasDirection(shape)) {
            const start: MapVector = geometry.pointInSpaceNearestTo(
                pointer,
                combatant.position,
                combatant.space_side_in_feet,
            );
            areaPath = areaOutline.pathFrom(start, pointer, 0);
        } else if (pointer !== null) {
            const center = geometry.areaPointAt(pointer);
            const centerPoint: MapVector = new MapVector(center.x_in_feet, center.y_in_feet);
            areaPath = areaOutline.pathFrom(centerPoint, centerPoint, 0);
        }
    }

    return (
        <g className="targeting" pointerEvents="none">
            {ranges.map((range: number, rangeIndex: number) =>
                geometry.isGrid ? (
                    <rect
                        key={range}
                        className={rangeIndex === 0 ? "range" : "range is-long"}
                        x={combatant.position.x_in_feet - range}
                        y={combatant.position.y_in_feet - range}
                        width={range * 2 + combatant.space_side_in_feet}
                        height={range * 2 + combatant.space_side_in_feet}
                    />
                ) : (
                    <circle
                        key={range}
                        className={rangeIndex === 0 ? "range" : "range is-long"}
                        cx={origin.x}
                        cy={origin.y}
                        r={range + distanceToEdge}
                    />
                ),
            )}
            {areaPath !== null && <path className="area" d={areaPath} />}
        </g>
    );
}
