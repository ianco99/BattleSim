import type { PointerEvent, ReactElement } from "react";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import { TableModel } from "../room/TableModel";
import type { MapVector } from "./MapVector";

export interface CombatantTokenProperties {
    combatant: CombatantView;
    middle: MapVector;
    isSelected: boolean;
    isActive: boolean;
    isTargeted: boolean;
    isChosen: boolean;
    onPointerDown: (event: PointerEvent<SVGGElement>) => void;
}

const tokenRadiusInFeet: number = 2.2;
const healthBarWidthInFeet: number = 4;

export function CombatantToken(properties: CombatantTokenProperties): ReactElement {
    const combatant: CombatantView = properties.combatant;
    const classNames: string[] = ["token", `side-${Math.min(combatant.side_id, 3)}`];
    if (properties.isSelected)
        classNames.push("is-selected");
    if (properties.isActive)
        classNames.push("is-active");
    if (properties.isTargeted || properties.isChosen)
        classNames.push("is-targeted");
    if (combatant.is_concealed)
        classNames.push("is-concealed");
    if (combatant.is_hiding)
        classNames.push("is-hiding");
    if (TableModel.isDown(combatant))
        classNames.push("is-down");

    return (
        <g
            className={classNames.join(" ")}
            transform={`translate(${properties.middle.x} ${properties.middle.y})`}
            onPointerDown={properties.onPointerDown}
            data-combatant={combatant.name}
        >
            <title>
                {combatant.name}: {TableModel.describeHealth(combatant.health)}
            </title>
            <circle className="token-ring" r={tokenRadiusInFeet + 0.35} />
            <circle className="token-body" r={tokenRadiusInFeet} />
            <text className="token-initials" dy="0.35em">
                {combatant.life_state === "dead" ? "✕" : TableModel.initialsOf(combatant.name)}
            </text>
            <rect
                className="token-health-back"
                x={-healthBarWidthInFeet / 2}
                y={tokenRadiusInFeet - 0.55}
                width={healthBarWidthInFeet}
                height={0.6}
                rx={0.3}
            />
            <rect
                className="token-health"
                x={-healthBarWidthInFeet / 2}
                y={tokenRadiusInFeet - 0.55}
                width={healthBarWidthInFeet * TableModel.healthFraction(combatant.health)}
                height={0.6}
                rx={0.3}
            />
            <text className="token-name" y={tokenRadiusInFeet + 1.7}>
                {combatant.name}
            </text>
            {combatant.conditions.length > 0 && (
                <text className="token-conditions" y={-tokenRadiusInFeet - 0.6}>
                    {combatant.conditions.length === 1
                        ? combatant.conditions[0]?.description
                        : `${combatant.conditions.length} conditions`}
                </text>
            )}
        </g>
    );
}
