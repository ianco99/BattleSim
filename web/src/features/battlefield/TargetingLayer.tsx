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
    const origin: MapVector = geometry.middleOf(combatant.position);
    const ranges: number[] = [];
    if (tool.normalRangeInFeet > 0)
        ranges.push(tool.normalRangeInFeet);
    if (tool.longestRangeInFeet > tool.normalRangeInFeet)
        ranges.push(tool.longestRangeInFeet);

    let areaPath: string | null = null;
    if (typeof tool.targeting === "object" && "area" in tool.targeting) {
        const shape = tool.targeting.area.shape;
        const areaOutline: AreaOutline = new AreaOutline(shape);
        if (AreaOutline.startsAtItsUser(shape)) {
            const isAimed: boolean = pointer !== null || !AreaOutline.hasDirection(shape);
            areaPath = isAimed ? areaOutline.pathFrom(origin, pointer ?? origin) : null;
        } else if (pointer !== null) {
            const center = geometry.areaPointAt(pointer);
            const centerPoint: MapVector = new MapVector(center.x_in_feet, center.y_in_feet);
            areaPath = areaOutline.pathFrom(centerPoint, centerPoint);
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
                        width={range * 2 + BattlefieldGeometry.cellSizeInFeet}
                        height={range * 2 + BattlefieldGeometry.cellSizeInFeet}
                    />
                ) : (
                    <circle
                        key={range}
                        className={rangeIndex === 0 ? "range" : "range is-long"}
                        cx={origin.x}
                        cy={origin.y}
                        r={range}
                    />
                ),
            )}
            {areaPath !== null && <path className="area" d={areaPath} />}
        </g>
    );
}
