import {
    useEffect,
    useMemo,
    useRef,
    useState,
    type Dispatch,
    type PointerEvent,
    type ReactElement,
    type RefObject,
    type SetStateAction,
} from "react";
import type { ActionAim } from "../../protocol/generated/ActionAim";
import type { AreaPlacement } from "../../protocol/generated/AreaPlacement";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { DungeonMasterCommand } from "../../protocol/generated/DungeonMasterCommand";
import type { MapPlacement } from "../../protocol/generated/MapPlacement";
import type { OccupiedSpace } from "../../protocol/generated/OccupiedSpace";
import type { Position } from "../../protocol/generated/Position";
import type { StrokeDraft } from "../../protocol/generated/StrokeDraft";
import type { StrokePoint } from "../../protocol/generated/StrokePoint";
import { useStore } from "../../services/useStore";
import { useRoom, type OpenRoom } from "../room/RoomContext";
import type { DrawTool, MeasureTool, TemplateTool } from "../room/TableTool";
import type { TableToolState } from "../room/TableToolStore";
import { AimPlanner } from "./AimPlanner";
import { AreaOutline } from "./AreaOutline";
import { BattlefieldCamera } from "./BattlefieldCamera";
import { BattlefieldGeometry } from "./BattlefieldGeometry";
import { BattlefieldScenery } from "./BattlefieldScenery";
import { CalibrationPrompt } from "./CalibrationPrompt";
import { CombatantToken } from "./CombatantToken";
import { MapBox } from "./MapBox";
import { MapVector } from "./MapVector";
import { MeasureLayer } from "./MeasureLayer";
import { MovementLayer } from "./MovementLayer";
import { PointerLayer } from "./PointerLayer";
import { TargetingLayer } from "./TargetingLayer";
import { TemplatePlanner } from "./TemplatePlanner";
import "./battlefield.css";

type Gesture =
    | { kind: "pan"; startPoint: MapVector; hasMoved: boolean }
    | { kind: "token"; combatantID: number; companionIDs: readonly number[] }
    | { kind: "ruler"; startPoint: MapVector }
    | { kind: "stroke"; points: readonly StrokePoint[] }
    | { kind: "calibration"; firstCorner: MapVector }
    | { kind: "selection"; firstCorner: MapVector };

const zoomStep: number = 1.2;
const shortestStrokeStepInFeet: number = 0.4;

export function BattlefieldView(): ReactElement {
    const { connection, toolStore, model }: OpenRoom = useRoom();
    const { tool, selectedCombatantID, selectedCombatantIDs, isIgnoringLimits, preview }: TableToolState =
        useStore(toolStore);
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
        MapBox | null,
        Dispatch<SetStateAction<MapBox | null>>,
    ] = useState<MapBox | null>(null);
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

    function spaceUnder(point: MapVector): OccupiedSpace {
        for (const combatant of model.table.combatants) {
            if (geometry.isInsideSpace(point, combatant.position, combatant.space_side_in_feet))
                return { position: combatant.position, side_in_feet: combatant.space_side_in_feet };
        }
        const cellSize: number = BattlefieldGeometry.cellSizeInFeet;
        return { position: geometry.spaceAt(point, cellSize), side_in_feet: cellSize };
    }

    function pressToken(event: PointerEvent<SVGGElement>, combatant: CombatantView): void {
        const isGroupMember: boolean =
            selectedCombatantIDs.length > 1 && selectedCombatantIDs.includes(combatant.id);
        if (model.isDungeonMaster && (event.shiftKey || event.ctrlKey)) {
            toolStore.toggleSelected(combatant.id);
            return;
        }
        if (!isGroupMember)
            toolStore.select(combatant.id);
        if (!model.canDrag(combatant)) {
            toolStore.inspect(combatant.id);
        } else {
            svgReference.current?.setPointerCapture(event.pointerId);
            setGesture({
                kind: "token",
                combatantID: combatant.id,
                companionIDs: isGroupMember
                    ? selectedCombatantIDs.filter((selectedID: number) => selectedID !== combatant.id)
                    : [],
            });
        }
    }

    function handleTokenPress(event: PointerEvent<SVGGElement>, combatant: CombatantView): void {
        if (event.button !== 0 || event.altKey)
            return;
        if (tool.kind === "aim" && AimPlanner.isAimedAtCreatures(tool)) {
            event.stopPropagation();
            void toolStore.chooseTarget(tool, combatant.id);
        } else if (tool.kind === "select") {
            event.stopPropagation();
            pressToken(event, combatant);
        }
    }

    function pressRuler(measureTool: MeasureTool, point: MapVector, isAddingCorner: boolean): void {
        const corner: MapVector = geometry.measuringPointAt(point);
        if (measureTool.corners.length === 0 || measureTool.isFinished) {
            toolStore.measure([corner]);
            setGesture({ kind: "ruler", startPoint: corner });
        } else if (isAddingCorner) {
            toolStore.measure([...measureTool.corners, corner]);
        } else {
            toolStore.finishMeasuring(measureTool, corner);
        }
    }

    function pressTemplate(templateTool: TemplateTool, point: MapVector): void {
        const isStartingOver: boolean =
            templateTool.placement !== null && AreaOutline.hasDirection(templateTool.shape);
        if (isStartingOver || TemplatePlanner.isWaitingForSource(templateTool)) {
            toolStore.use({ ...templateTool, sourceSpace: spaceUnder(point), placement: null });
            return;
        }
        const placement: AreaPlacement | null = TemplatePlanner.placementAt(
            templateTool,
            geometry,
            point,
            spaceUnder(point),
        );
        if (placement !== null)
            toolStore.placeTemplate(templateTool, placement);
    }

    function handlePress(event: PointerEvent<SVGSVGElement>): void {
        const point: MapVector = pointAt(event.clientX, event.clientY);
        setPointer(point);
        const isSelectingSeveral: boolean = tool.kind === "select" && event.shiftKey && model.isDungeonMaster;
        const isPanning: boolean = event.button === 1 || (tool.kind === "select" && !isSelectingSeveral);
        if (event.altKey || (tool.kind === "ping" && event.button === 0)) {
            connection.point({ ping: { point: strokePointAt(point) } });
            if (tool.kind === "ping")
                toolStore.cancel();
        } else if (isPanning) {
            svgReference.current?.setPointerCapture(event.pointerId);
            setGesture({ kind: "pan", startPoint: point, hasMoved: false });
        } else if (event.button !== 0) {
            toolStore.cancel();
        } else if (isSelectingSeveral) {
            svgReference.current?.setPointerCapture(event.pointerId);
            setGesture({ kind: "selection", firstCorner: point });
        } else if (tool.kind === "measure") {
            svgReference.current?.setPointerCapture(event.pointerId);
            pressRuler(tool, point, event.shiftKey);
        } else if (tool.kind === "template") {
            pressTemplate(tool, point);
        } else if (tool.kind === "draw") {
            svgReference.current?.setPointerCapture(event.pointerId);
            setGesture({ kind: "stroke", points: [strokePointAt(point)] });
        } else if (tool.kind === "calibrate") {
            svgReference.current?.setPointerCapture(event.pointerId);
            setCalibrationBox(null);
            setGesture({ kind: "calibration", firstCorner: point });
        } else if (tool.kind === "move") {
            const destination: Position = geometry.spaceAt(point, spaceSideOf(tool.combatantID));
            if (event.shiftKey)
                toolStore.addWaypoint(tool, destination);
            else
                void toolStore.finishMove(tool, destination);
        } else if (tool.kind === "aim" && AimPlanner.isWaitingForWallStart(tool)) {
            toolStore.startWall(tool, geometry.spaceAt(point, BattlefieldGeometry.cellSizeInFeet));
        } else if (tool.kind === "aim") {
            const aim: ActionAim | null = AimPlanner.aimAt(
                tool,
                geometry,
                point,
                spaceSideOf(tool.combatantID),
            );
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
            const aim: ActionAim | null = AimPlanner.aimAt(
                tool,
                geometry,
                point,
                spaceSideOf(tool.combatantID),
            );
            if (aim !== null)
                toolStore.previewAim(tool, aim);
        } else if (tool.kind === "template" && tool.placement === null && hasChangedSpace(previousPointer, point)) {
            const placement: AreaPlacement | null = TemplatePlanner.placementAt(
                tool,
                geometry,
                point,
                spaceUnder(point),
            );
            if (placement !== null)
                toolStore.previewTemplate(tool, placement);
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
                dropTokens(finishedGesture.combatantID, finishedGesture.companionIDs, point);
                break;
            case "ruler": {
                const lastCorner: MapVector = geometry.measuringPointAt(point);
                const isDragged: boolean = lastCorner.minus(finishedGesture.startPoint).length() > 0;
                if (tool.kind === "measure" && isDragged)
                    toolStore.finishMeasuring(tool, lastCorner);
                break;
            }
            case "selection":
                toolStore.selectTogether(combatantsInside(new MapBox(finishedGesture.firstCorner, point)));
                break;
            case "stroke":
                if (tool.kind === "draw" && finishedGesture.points.length > 1)
                    void connection.request({ draw_stroke: { shape: shapeOf(tool, finishedGesture.points) } });
                break;
            case "calibration":
                if (Math.abs(point.x - finishedGesture.firstCorner.x) > 0.5)
                    setCalibrationBox(new MapBox(finishedGesture.firstCorner, point));
                break;
        }
    }

    function combatantsInside(box: MapBox): number[] {
        const combatantIDs: number[] = [];
        for (const combatant of model.table.combatants) {
            if (box.contains(geometry.middleOf(combatant.position, combatant.space_side_in_feet)))
                combatantIDs.push(combatant.id);
        }
        return combatantIDs;
    }

    function dropTokens(combatantID: number, companionIDs: readonly number[], point: MapVector): void {
        const combatant: CombatantView | null = model.combatant(combatantID);
        if (combatant === null)
            return;
        const position: Position = geometry.spaceAt(point, combatant.space_side_in_feet);
        if (BattlefieldGeometry.isSamePosition(position, combatant.position)) {
            toolStore.inspect(combatantID);
            return;
        }

        const isMovingOnItsTurn: boolean = model.activeTurnOf(combatantID) !== null && !isIgnoringLimits;
        if (companionIDs.length > 0)
            void connection.commandTogether(placementsOf([combatantID, ...companionIDs], dragOffset(combatant, point)));
        else if (isMovingOnItsTurn)
            void toolStore.submit({ move: { combatant_id: combatantID, waypoints: [position] } });
        else if (model.isDungeonMaster)
            void connection.command({ place_combatant: { combatant_id: combatantID, position } });
        else
            void connection.request({ move_token: { combatant_id: combatantID, position } });
    }

    function placementsOf(combatantIDs: readonly number[], offset: MapVector): DungeonMasterCommand[] {
        const commands: DungeonMasterCommand[] = [];
        for (const combatantID of combatantIDs) {
            const combatant: CombatantView | null = model.combatant(combatantID);
            if (combatant !== null)
                commands.push({
                    place_combatant: { combatant_id: combatantID, position: movedPositionOf(combatant, offset) },
                });
        }
        return commands;
    }

    function dragOffset(combatant: CombatantView, point: MapVector): MapVector {
        const spaceSide: number = combatant.space_side_in_feet;
        const nextMiddle: MapVector = geometry.middleOf(geometry.spaceAt(point, spaceSide), spaceSide);
        return nextMiddle.minus(geometry.middleOf(combatant.position, spaceSide));
    }

    function movedPositionOf(combatant: CombatantView, offset: MapVector): Position {
        const spaceSide: number = combatant.space_side_in_feet;
        return geometry.spaceAt(geometry.middleOf(combatant.position, spaceSide).plus(offset), spaceSide);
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
        const spaceSide: number = combatant.space_side_in_feet;
        const isDragged: boolean =
            gesture?.kind === "token" &&
            (gesture.combatantID === combatant.id || gesture.companionIDs.includes(combatant.id));
        if (!isDragged || pointer === null || draggedCombatant === null)
            return geometry.middleOf(combatant.position, spaceSide);
        return geometry.middleOf(movedPositionOf(combatant, dragOffset(draggedCombatant, pointer)), spaceSide);
    }

    function cornersToShow(measureTool: MeasureTool): readonly MapVector[] {
        if (measureTool.isFinished || pointer === null)
            return measureTool.corners;
        return [...measureTool.corners, geometry.measuringPointAt(pointer)];
    }

    function templateOutline(templateTool: TemplateTool): string | null {
        const placement: AreaPlacement | null =
            templateTool.placement ??
            (pointer === null
                ? null
                : TemplatePlanner.placementAt(templateTool, geometry, pointer, spaceUnder(pointer)));
        return placement === null ? null : new AreaOutline(templateTool.shape, geometry).placed(placement);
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
    const templatePath: string | null = tool.kind === "template" ? templateOutline(tool) : null;
    const mapPlacement: MapPlacement | null = model.table.map_placement;
    const isWaitingBehindCurtain: boolean = model.table.is_curtain_drawn && !model.isDungeonMaster;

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
                role="application"
                aria-label="Battlefield"
            >
                <BattlefieldScenery
                    geometry={geometry}
                    unfinishedStroke={
                        gesture?.kind === "stroke" && tool.kind === "draw" ? shapeOf(tool, gesture.points) : null
                    }
                    isErasing={tool.kind === "erase"}
                />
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
                {templatePath !== null && (
                    <g className="targeting" pointerEvents="none">
                        <path className="area" d={templatePath} />
                    </g>
                )}
                {model.combatantsInDrawingOrder(selectedCombatantID).map((combatant: CombatantView) => (
                    <CombatantToken
                        key={combatant.id}
                        combatant={combatant}
                        middle={middleOf(combatant)}
                        isSelected={selectedCombatantIDs.includes(combatant.id)}
                        isActive={model.activeTurnOf(combatant.id) !== null}
                        isTargeted={preview?.target_ids.includes(combatant.id) ?? false}
                        isChosen={tool.kind === "aim" && tool.chosenTargetIDs.includes(combatant.id)}
                        onPointerDown={(event: PointerEvent<SVGGElement>): void => handleTokenPress(event, combatant)}
                    />
                ))}
                {(gesture?.kind === "calibration" || gesture?.kind === "selection") && pointer !== null && (
                    <BoxFrame box={new MapBox(gesture.firstCorner, pointer)} />
                )}
                {calibrationBox !== null && tool.kind === "calibrate" && <BoxFrame box={calibrationBox} />}
                {tool.kind === "measure" && (
                    <MeasureLayer corners={cornersToShow(tool)} geometry={geometry} ownerName={null} />
                )}
                <PointerLayer geometry={geometry} />
            </svg>
            {isWaitingBehindCurtain && (
                <p className="curtain" role="status">
                    The DM is preparing the scene…
                </p>
            )}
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

function BoxFrame(properties: { box: MapBox }): ReactElement {
    const box: MapBox = properties.box;
    return (
        <rect
            className="box-frame"
            x={box.left}
            y={box.top}
            width={box.width}
            height={box.height}
            pointerEvents="none"
        />
    );
}
