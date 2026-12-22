import type { ReactElement } from "react";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { Position } from "../../protocol/generated/Position";
import type { Preview } from "../../protocol/generated/Preview";
import type { BattlefieldGeometry } from "./BattlefieldGeometry";
import type { MapVector } from "./MapVector";

export interface MovementLayerProperties {
    combatant: CombatantView;
    waypoints: readonly Position[];
    destination: Position | null;
    geometry: BattlefieldGeometry;
    preview: Preview | null;
}

export function MovementLayer(properties: MovementLayerProperties): ReactElement | null {
    const { combatant, waypoints, destination, geometry, preview }: MovementLayerProperties = properties;
    const stops: MapVector[] = [geometry.middleOf(combatant.position, combatant.space_side_in_feet)];
    for (const waypoint of waypoints)
        stops.push(geometry.middleOf(waypoint, combatant.space_side_in_feet));
    if (destination !== null)
        stops.push(geometry.middleOf(destination, combatant.space_side_in_feet));
    const end: MapVector | undefined = stops[stops.length - 1];
    if (stops.length < 2 || end === undefined)
        return null;

    const points: string[] = [];
    for (const stop of stops)
        points.push(`${stop.x},${stop.y}`);
    const isBlocked: boolean = preview !== null && preview.problem !== null;
    const label: string | null =
        preview?.problem ??
        (preview?.movement_cost_in_feet != null ? `${preview.movement_cost_in_feet} ft` : null);

    return (
        <g className={isBlocked ? "movement is-blocked" : "movement"} pointerEvents="none">
            <polyline points={points.join(" ")} />
            <circle cx={end.x} cy={end.y} r={1} />
            {label !== null && (
                <text x={end.x} y={end.y - 2.6}>
                    {label}
                </text>
            )}
        </g>
    );
}
