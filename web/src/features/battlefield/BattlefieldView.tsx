import {
    useEffect,
    useMemo,
    useRef,
    useState,
    type Dispatch,
    type KeyboardEvent as ReactKeyboardEvent,
    type PointerEvent,
    type ReactElement,
    type RefObject,
    type SetStateAction,
} from "react";
import type { ActionAim } from "../../protocol/generated/ActionAim";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { Position } from "../../protocol/generated/Position";
import type { Stroke } from "../../protocol/generated/Stroke";
import type { StrokeDraft } from "../../protocol/generated/StrokeDraft";
import type { StrokePoint } from "../../protocol/generated/StrokePoint";
import type { ApplicationServices } from "../../services/ApplicationServices";
import { useServices } from "../../services/ServicesContext";
import { useStore } from "../../services/useStore";
import { useRoom, type OpenRoom } from "../room/RoomContext";
import type { DrawTool } from "../room/TableTool";
import type { TableToolState } from "../room/TableToolStore";
import { AimPlanner } from "./AimPlanner";
import { BattlefieldCamera } from "./BattlefieldCamera";
import { BattlefieldGeometry } from "./BattlefieldGeometry";
import { CalibrationPrompt } from "./CalibrationPrompt";
import { CombatantToken } from "./CombatantToken";
import { LastingAreaLayer } from "./LastingAreaLayer";
import { MapVector } from "./MapVector";
import { MovementLayer } from "./MovementLayer";
import { StrokeShape } from "./StrokeShape";
import { TargetingLayer } from "./TargetingLayer";
import "./battlefield.css";

type Gesture =
    | { kind: "pan"; startPoint: MapVector; hasMoved: boolean }
    | { kind: "token"; combatantID: number; startPosition: Position }
    | { kind: "stroke"; points: readonly StrokePoint[] }
    | { kind: "box"; firstCorner: MapVector };

export interface CalibrationBox {
    firstCorner: MapVector;
    secondCorner: MapVector;
}

const zoomStep: number = 1.2;
const shortestStrokeStepInFeet: number = 0.4;

export function BattlefieldView(): ReactElement {
    const services: ApplicationServices = useServices();
    const { connection, toolStore, model }: OpenRoom = useRoom();
    const { tool, selectedCombatantID, preview }: TableToolState = useStore(toolStore);
    const strokes: readonly Stroke[] = useStore(connection).content?.strokes ?? [];
    const settingsText: string = JSON.stringify(model.table.battlefield);
    const geometry: BattlefieldGeometry = useMemo(
        () => new BattlefieldGeometry(model.table.battlefield),
        [settingsText],
    );
    const [camera, setCamera]: [BattlefieldCamera, Dispatch<SetStateAction<BattlefieldCamera>>] =
        useState<BattlefieldCamera>(() => BattlefieldCamera.showingAll(geometry));
    const [pointer, setPointer]: [MapVector | null, Dispatch<SetStateAction<MapVector | null>>] =
        useState<MapVector | null>(null);
    const [gesture, setGesture]: [Gesture | null, Dispatch<SetStateAction<Gesture | null>>] =
        useState<Gesture | null>(null);
    const [calibrationBox, setCalibrationBox]: [
        CalibrationBox | null,
        Dispatch<SetStateAction<CalibrationBox | null>>,
    ] = useState<CalibrationBox | null>(null);
    const svgReference: RefObject<SVGSVGElement | null> = useRef<SVGSVGElement | null>(null);

    useEffect((): void => setCamera(BattlefieldCamera.showingAll(geometry)), [geometry]);

    useEffect((): (() => void) => {
        const svg: SVGSVGElement | null = svgReference.current;
        function zoom(event: WheelEvent): void {
            event.preventDefault();
            const point: MapVector = pointAt(event.clientX, event.clientY);
            const factor: number = event.deltaY > 0 ? zoomStep : 1 / zoomStep;
            setCamera((current: BattlefieldCamera) => current.zoomedAt(point, factor, geometry));
        }
        svg?.addEventListener("wheel", zoom, { passive: false });
        return (): void => svg?.removeEventListener("wheel", zoom);
    }, [geometry]);

    useEffect((): (() => void) => {
        function cancelOnEscape(event: KeyboardEvent): void {
            if (event.key === "Escape")
                toolStore.cancel();
        }
        window.addEventListener("keydown", cancelOnEscape);
        return (): void => window.removeEventListener("keydown", cancelOnEscape);
    }, [toolStore]);

    function pointAt(clientX: number, clientY: number): MapVector {
        const matrix: DOMMatrix | null | undefined = svgReference.current?.getScreenCTM();
        if (matrix === null || matrix === undefined)
            return new MapVector(0, 0);
        const point: DOMPoint = new DOMPoint(clientX, clientY).matrixTransform(matrix.inverse());
        return new MapVector(point.x, point.y);
    }

    function strokePointAt(point: MapVector): StrokePoint {
        return { x_in_feet: Math.round(point.x * 100) / 100, y_in_feet: Math.round(point.y * 100) / 100 };
    }

    function canDrag(combatant: CombatantView): boolean {
        if (model.isDungeonMaster)
            return true;
        return model.canControl(combatant) && model.activeTurnOf(combatant.id) !== null;
    }

    function handleTokenPress(event: PointerEvent<SVGGElement>, combatant: CombatantView): void {
        if (event.button !== 0)
            return;
        if (tool.kind === "aim" && AimPlanner.isAimedAtCreatures(tool)) {
            event.stopPropagation();
            void toolStore.chooseTarget(tool, combatant.id);
        } else if (tool.kind === "select") {
            event.stopPropagation();
            toolStore.select(combatant.id);
            if (canDrag(combatant)) {
                svgReference.current?.setPointerCapture(event.pointerId);
                setGesture({ kind: "token", combatantID: combatant.id, startPosition: combatant.position });
            }
        }
    }

    function handlePress(event: PointerEvent<SVGSVGElement>): void {
        const point: MapVector = pointAt(event.clientX, event.clientY);
        setPointer(point);
        const isPanning: boolean = event.button === 1 || tool.kind === "select";
        if (isPanning) {
            svgReference.current?.setPointerCapture(event.pointerId);
            setGesture({ kind: "pan", startPoint: point, hasMoved: false });
        } else if (event.button !== 0) {
            toolStore.cancel();
        } else if (tool.kind === "draw") {
            svgReference.current?.setPointerCapture(event.pointerId);
            setGesture({ kind: "stroke", points: [strokePointAt(point)] });
        } else if (tool.kind === "calibrate") {
            svgReference.current?.setPointerCapture(event.pointerId);
            setCalibrationBox(null);
            setGesture({ kind: "box", firstCorner: point });
        } else if (tool.kind === "move") {
            const destination: Position = geometry.spaceAt(point, spaceSideOf(tool.combatantID));
            if (event.shiftKey)
                toolStore.addWaypoint(tool, destination);
            else
                void toolStore.finishMove(tool, destination);
        } else if (tool.kind === "aim" && AimPlanner.isWaitingForWallStart(tool)) {
            toolStore.startWall(tool, geometry.spaceAt(point, BattlefieldGeometry.cellSizeInFeet));
        } else if (tool.kind === "aim") {
            const aim: ActionAim | null = AimPlanner.aimAt(tool, geometry, point);
            if (aim !== null)
                void toolStore.confirmAim(tool, aim);
        }
    }

    function handleMovement(event: PointerEvent<SVGSVGElement>): void {
        const point: MapVector = pointAt(event.clientX, event.clientY);
        if (gesture?.kind === "pan") {
            setCamera(camera.movedBy(gesture.startPoint.minus(point)));
            setGesture({ ...gesture, hasMoved: true });
            return;
        }

        const previousPointer: MapVector | null = pointer;
        setPointer(point);
        if (gesture?.kind === "stroke")
            extendStroke(gesture.points, strokePointAt(point));
        else if (tool.kind === "move" && hasChangedSpace(previousPointer, point))
            toolStore.previewMove(tool, geometry.spaceAt(point, spaceSideOf(tool.combatantID)));
        else if (tool.kind === "aim" && hasChangedSpace(previousPointer, point)) {
            const aim: ActionAim | null = AimPlanner.aimAt(tool, geometry, point);
            if (aim !== null)
                toolStore.previewAim(tool, aim);
        }
    }

    function hasChangedSpace(previousPoint: MapVector | null, point: MapVector): boolean {
        if (previousPoint === null)
            return true;
        const cellSize: number = BattlefieldGeometry.cellSizeInFeet;
        return (
            !BattlefieldGeometry.isSamePosition(
                geometry.spaceAt(previousPoint, cellSize),
                geometry.spaceAt(point, cellSize),
            ) ||
            !BattlefieldGeometry.isSamePosition(geometry.areaPointAt(previousPoint), geometry.areaPointAt(point))
        );
    }

    function extendStroke(points: readonly StrokePoint[], point: StrokePoint): void {
        if (tool.kind !== "draw")
            return;
        const last: StrokePoint | undefined = points[points.length - 1];
        const isFarEnough: boolean =
            last === undefined ||
            Math.hypot(last.x_in_feet - point.x_in_feet, last.y_in_feet - point.y_in_feet) >= shortestStrokeStepInFeet;
        if (tool.strokeKind !== "freehand")
            setGesture({ kind: "stroke", points: [points[0] ?? point, point] });
        else if (isFarEnough)
            setGesture({ kind: "stroke", points: [...points, point] });
    }

    function handleRelease(event: PointerEvent<SVGSVGElement>): void {
        const point: MapVector = pointAt(event.clientX, event.clientY);
        const finishedGesture: Gesture | null = gesture;
        setGesture(null);
        if (finishedGesture === null)
            return;

        switch (finishedGesture.kind) {
            case "pan":
                if (!finishedGesture.hasMoved)
                    toolStore.select(null);
                break;
            case "token":
                dropToken(finishedGesture.combatantID, finishedGesture.startPosition, point);
                break;
            case "stroke":
                if (tool.kind === "draw" && finishedGesture.points.length > 1)
                    void connection.request({ draw_stroke: { shape: shapeOf(tool, finishedGesture.points) } });
                break;
            case "box":
                if (Math.abs(point.x - finishedGesture.firstCorner.x) > 0.5)
                    setCalibrationBox({ firstCorner: finishedGesture.firstCorner, secondCorner: point });
                break;
        }
    }

    function dropToken(combatantID: number, startPosition: Position, point: MapVector): void {
        const position: Position = geometry.spaceAt(point, spaceSideOf(combatantID));
        if (BattlefieldGeometry.isSamePosition(position, startPosition))
            return;
        const isMovingOnItsTurn: boolean = model.activeTurnOf(combatantID) !== null;
        if (isMovingOnItsTurn)
            void toolStore.submit({ move: { combatant_id: combatantID, waypoints: [position] } });
        else if (model.isDungeonMaster)
            void connection.request({
                command_battle: { command: { place_combatant: { combatant_id: combatantID, position } } },
            });
    }

    function shapeOf(drawTool: DrawTool, points: readonly StrokePoint[]): StrokeDraft {
        return {
            kind: drawTool.strokeKind,
            color: drawTool.color,
            width_in_feet: drawTool.widthInFeet,
            is_filled: drawTool.isFilled,
            points: [...points],
        };
    }

    function middleOf(combatant: CombatantView): MapVector {
        const isDragged: boolean = gesture?.kind === "token" && gesture.combatantID === combatant.id;
        const spaceSide: number = combatant.space_side_in_feet;
        return isDragged && pointer !== null
            ? geometry.middleOf(geometry.spaceAt(pointer, spaceSide), spaceSide)
            : geometry.middleOf(combatant.position, spaceSide);
    }

    function spaceSideOf(combatantID: number): number {
        return model.combatant(combatantID)?.space_side_in_feet ?? BattlefieldGeometry.cellSizeInFeet;
    }

    function zoomBy(factor: number): void {
        setCamera((current: BattlefieldCamera) => current.zoomedAt(current.middle(), factor, geometry));
    }

    const draggedCombatant: CombatantView | null =
        gesture?.kind === "token" ? model.combatant(gesture.combatantID) : null;
    const toolCombatant: CombatantView | null =
        tool.kind === "move" || tool.kind === "aim" ? model.combatant(tool.combatantID) : null;
    const mapPlacement = model.table.map_placement;

    return (
        <div className="battlefield">
            <svg
                ref={svgReference}
                className={`battlefield-canvas uses-${tool.kind}`}
                viewBox={camera.viewBox()}
                onPointerDown={handlePress}
                onPointerMove={handleMovement}
                onPointerUp={handleRelease}
                onPointerLeave={(): void => setPointer(null)}
                onContextMenu={(event: React.MouseEvent): void => event.preventDefault()}
                onKeyDown={(event: ReactKeyboardEvent): void => event.stopPropagation()}
                role="application"
                aria-label="Battlefield"
            >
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
                        <StrokeShape
                            key={stroke.stroke_id}
                            shape={stroke.shape}
                            onErase={
                                tool.kind === "erase"
                                    ? (): void =>
                                          void connection.request({ erase_strokes: { stroke_ids: [stroke.stroke_id] } })
                                    : null
                            }
                        />
                    ))}
                    {gesture?.kind === "stroke" && tool.kind === "draw" && (
                        <StrokeShape shape={shapeOf(tool, gesture.points)} onErase={null} />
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
                {tool.kind === "aim" && toolCombatant !== null && (
                    <TargetingLayer tool={tool} combatant={toolCombatant} geometry={geometry} pointer={pointer} />
                )}
                {tool.kind === "move" && toolCombatant !== null && (
                    <MovementLayer
                        combatant={toolCombatant}
                        waypoints={tool.waypoints}
                        destination={pointer === null ? null : geometry.spaceAt(pointer, toolCombatant.space_side_in_feet)}
                        geometry={geometry}
                        preview={preview}
                    />
                )}
                {draggedCombatant !== null && pointer !== null && (
                    <MovementLayer
                        combatant={draggedCombatant}
                        waypoints={[]}
                        destination={geometry.spaceAt(pointer, draggedCombatant.space_side_in_feet)}
                        geometry={geometry}
                        preview={null}
                    />
                )}
                {model.combatantsInDrawingOrder(selectedCombatantID).map((combatant: CombatantView) => (
                    <CombatantToken
                        key={combatant.id}
                        combatant={combatant}
                        middle={middleOf(combatant)}
                        isSelected={combatant.id === selectedCombatantID}
                        isActive={model.activeTurnOf(combatant.id) !== null}
                        isTargeted={preview?.target_ids.includes(combatant.id) ?? false}
                        isChosen={tool.kind === "aim" && tool.chosenTargetIDs.includes(combatant.id)}
                        onPointerDown={(event: PointerEvent<SVGGElement>): void => handleTokenPress(event, combatant)}
                    />
                ))}
                {gesture?.kind === "box" && pointer !== null && (
                    <CalibrationFrame firstCorner={gesture.firstCorner} secondCorner={pointer} />
                )}
                {calibrationBox !== null && tool.kind === "calibrate" && <CalibrationFrame {...calibrationBox} />}
            </svg>
            <div className="battlefield-zoom">
                <button type="button" className="quiet small" aria-label="Zoom in" onClick={(): void => zoomBy(1 / zoomStep)}>
                    +
                </button>
                <button type="button" className="quiet small" aria-label="Zoom out" onClick={(): void => zoomBy(zoomStep)}>
                    −
                </button>
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void => setCamera(BattlefieldCamera.showingAll(geometry))}
                >
                    Show all
                </button>
            </div>
            {calibrationBox !== null && tool.kind === "calibrate" && mapPlacement !== null && (
                <CalibrationPrompt
                    box={calibrationBox}
                    placement={mapPlacement}
                    onFinished={(): void => {
                        setCalibrationBox(null);
                        toolStore.cancel();
                    }}
                />
            )}
        </div>
    );
}

function CalibrationFrame(properties: CalibrationBox): ReactElement {
    return (
        <rect
            className="calibration-frame"
            x={Math.min(properties.firstCorner.x, properties.secondCorner.x)}
            y={Math.min(properties.firstCorner.y, properties.secondCorner.y)}
            width={Math.abs(properties.firstCorner.x - properties.secondCorner.x)}
            height={Math.abs(properties.firstCorner.y - properties.secondCorner.y)}
            pointerEvents="none"
        />
    );
}
