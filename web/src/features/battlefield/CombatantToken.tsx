import type { PointerEvent, ReactElement } from "react";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { ConditionView } from "../../protocol/generated/ConditionView";
import { ConditionChoices } from "../room/ConditionChoices";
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

const gapToEdgeInFeet: number = 0.3;
const healthBarWidthPerRadius: number = 1.8;
const mediumSpaceSideInFeet: number = 5;

export function CombatantToken(properties: CombatantTokenProperties): ReactElement {
    const combatant: CombatantView = properties.combatant;
    const tokenRadiusInFeet: number = combatant.space_side_in_feet / 2 - gapToEdgeInFeet;
    const healthBarWidthInFeet: number = tokenRadiusInFeet * healthBarWidthPerRadius;
    const classNames: string[] = ["token", TableModel.sideClassName(combatant.side_id)];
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

    function describeConditions(): string {
        const firstCondition: ConditionView | undefined = combatant.conditions[0];
        if (firstCondition === undefined)
            return "";
        if (combatant.conditions.length > 1)
            return `${combatant.conditions.length} conditions`;
        return ConditionChoices.nameOf(firstCondition.condition);
    }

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
            <text
                className="token-initials"
                dy="0.35em"
                transform={`scale(${combatant.space_side_in_feet / mediumSpaceSideInFeet})`}
            >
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
            <text className="token-conditions" y={-tokenRadiusInFeet - 0.6}>
                {describeConditions()}
            </text>
        </g>
    );
}
