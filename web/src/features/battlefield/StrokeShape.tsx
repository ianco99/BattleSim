import type { PointerEvent, ReactElement } from "react";
import type { StrokeDraft } from "../../protocol/generated/StrokeDraft";
import type { StrokePoint } from "../../protocol/generated/StrokePoint";

export interface StrokeShapeProperties {
    shape: StrokeDraft;
    onErase: (() => void) | null;
}

export function StrokeShape(properties: StrokeShapeProperties): ReactElement {
    const shape: StrokeDraft = properties.shape;
    const onErase: (() => void) | null = properties.onErase;

    return (
        <g
            stroke={shape.color}
            strokeWidth={shape.width_in_feet}
            strokeLinecap="round"
            strokeLinejoin="round"
            fill={shape.is_filled ? shape.color : "none"}
            fillOpacity={0.35}
            pointerEvents={onErase === null ? "none" : "visiblePainted"}
            onPointerDown={(): void => onErase?.()}
            onPointerEnter={(event: PointerEvent): void => {
                if (event.buttons === 1)
                    onErase?.();
            }}
        >
            <StrokeOutline shape={shape} />
        </g>
    );
}

function StrokeOutline(properties: { shape: StrokeDraft }): ReactElement | null {
    const shape: StrokeDraft = properties.shape;
    const first: StrokePoint | undefined = shape.points[0];
    const last: StrokePoint | undefined = shape.points[shape.points.length - 1];
    if (first === undefined || last === undefined)
        return null;

    const left: number = Math.min(first.x_in_feet, last.x_in_feet);
    const top: number = Math.min(first.y_in_feet, last.y_in_feet);
    const width: number = Math.abs(last.x_in_feet - first.x_in_feet);
    const height: number = Math.abs(last.y_in_feet - first.y_in_feet);

    switch (shape.kind) {
        case "rectangle":
            return <rect x={left} y={top} width={width} height={height} />;
        case "ellipse":
            return <ellipse cx={left + width / 2} cy={top + height / 2} rx={width / 2} ry={height / 2} />;
        case "line":
        case "freehand": {
            const points: string[] = [];
            for (const point of shape.points)
                points.push(`${point.x_in_feet},${point.y_in_feet}`);
            return <polyline points={points.join(" ")} />;
        }
    }
}
