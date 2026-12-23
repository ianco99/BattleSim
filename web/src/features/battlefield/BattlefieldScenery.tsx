import type { ReactElement } from "react";
import type { MapPlacement } from "../../protocol/generated/MapPlacement";
import type { Stroke } from "../../protocol/generated/Stroke";
import type { StrokeDraft } from "../../protocol/generated/StrokeDraft";
import type { ApplicationServices } from "../../services/ApplicationServices";
import { useServices } from "../../services/ServicesContext";
import { useStore } from "../../services/useStore";
import { useRoom, type OpenRoom } from "../room/RoomContext";
import type { BattlefieldGeometry } from "./BattlefieldGeometry";
import { LastingAreaLayer } from "./LastingAreaLayer";
import { StrokeShape } from "./StrokeShape";

export interface BattlefieldSceneryProperties {
    geometry: BattlefieldGeometry;
    unfinishedStroke: StrokeDraft | null;
    isErasing: boolean;
}

export function BattlefieldScenery(properties: BattlefieldSceneryProperties): ReactElement {
    const services: ApplicationServices = useServices();
    const { connection, model }: OpenRoom = useRoom();
    const geometry: BattlefieldGeometry = properties.geometry;
    const strokes: readonly Stroke[] = useStore(connection).content?.strokes ?? [];
    const mapPlacement: MapPlacement | null = model.table.map_placement;

    function eraserOf(stroke: Stroke): (() => void) | null {
        if (!properties.isErasing)
            return null;
        return (): void => void connection.request({ erase_strokes: { stroke_ids: [stroke.stroke_id] } });
    }

    return (
        <>
            <defs>
                <pattern id="battlefield-grid" width={5} height={5} patternUnits="userSpaceOnUse">
                    <path d="M 5 0 L 0 0 0 5" />
                </pattern>
                <clipPath id="battlefield-edge">
                    <rect width={geometry.widthInFeet} height={geometry.heightInFeet} />
                </clipPath>
            </defs>
            <rect className="ground" width={geometry.widthInFeet} height={geometry.heightInFeet} />
            {mapPlacement !== null && (
                <image
                    href={services.apiClient.mapUrl(mapPlacement.image_id)}
                    x={mapPlacement.left_in_feet}
                    y={mapPlacement.top_in_feet}
                    width={mapPlacement.width_in_feet}
                    height={mapPlacement.height_in_feet}
                    preserveAspectRatio="none"
                    clipPath="url(#battlefield-edge)"
                />
            )}
            <g clipPath="url(#battlefield-edge)">
                {strokes.map((stroke: Stroke) => (
                    <StrokeShape key={stroke.stroke_id} shape={stroke.shape} onErase={eraserOf(stroke)} />
                ))}
                {properties.unfinishedStroke !== null && (
                    <StrokeShape shape={properties.unfinishedStroke} onErase={null} />
                )}
            </g>
            {geometry.isGrid && (
                <rect
                    width={geometry.widthInFeet}
                    height={geometry.heightInFeet}
                    fill="url(#battlefield-grid)"
                    pointerEvents="none"
                />
            )}
            <rect
                className="battlefield-frame"
                width={geometry.widthInFeet}
                height={geometry.heightInFeet}
                pointerEvents="none"
            />
            <g clipPath="url(#battlefield-edge)">
                <LastingAreaLayer areas={model.table.areas} geometry={geometry} />
            </g>
        </>
    );
}
