import { describe, expect, test } from "vitest";
import { AimPlanner } from "../src/features/battlefield/AimPlanner";
import { AreaOutline } from "../src/features/battlefield/AreaOutline";
import { BattlefieldCamera } from "../src/features/battlefield/BattlefieldCamera";
import { BattlefieldGeometry } from "../src/features/battlefield/BattlefieldGeometry";
import { MapCalibration } from "../src/features/battlefield/MapCalibration";
import { MapVector } from "../src/features/battlefield/MapVector";
import type { ActionAim } from "../src/protocol/generated/ActionAim";
import type { AimTool } from "../src/features/room/TableTool";
import type { MapPlacement } from "../src/protocol/generated/MapPlacement";
import type { OccupiedSpace } from "../src/protocol/generated/OccupiedSpace";

const grid: BattlefieldGeometry = new BattlefieldGeometry({ grid: { columns: 20, rows: 10 } });
const sketch: BattlefieldGeometry = new BattlefieldGeometry({ sketch: { width_in_feet: 90, height_in_feet: 60 } });

describe("BattlefieldGeometry", () => {
    test("snaps to the square under the pointer on a grid", () => {
        expect(grid.spaceAt(new MapVector(12.4, 9.9), 5)).toEqual({ x_in_feet: 10, y_in_feet: 5 });
        expect(grid.middleOf({ x_in_feet: 10, y_in_feet: 5 }, 5)).toEqual(new MapVector(12.5, 7.5));
    });

    test("keeps a large token centered on the pointer and inside the grid", () => {
        expect(grid.spaceAt(new MapVector(21, 21), 10)).toEqual({ x_in_feet: 15, y_in_feet: 15 });
        expect(grid.spaceAt(new MapVector(500, 500), 15)).toEqual({ x_in_feet: 85, y_in_feet: 35 });
        expect(grid.middleOf({ x_in_feet: 15, y_in_feet: 15 }, 10)).toEqual(new MapVector(20, 20));
    });

    test("starts directed areas in the nearest square of a large creature", () => {
        const position = { x_in_feet: 20, y_in_feet: 20 };
        expect(grid.pointInSpaceNearestTo(new MapVector(60, 27), position, 15)).toEqual(new MapVector(32.5, 27.5));
        expect(grid.pointInSpaceNearestTo(new MapVector(0, 0), position, 15)).toEqual(new MapVector(22.5, 22.5));
        expect(sketch.pointInSpaceNearestTo(new MapVector(90, 20), position, 5)).toEqual(new MapVector(20, 20));
    });

    test("snaps areas to the nearest corner on a grid", () => {
        expect(grid.areaPointAt(new MapVector(12.6, 7.4))).toEqual({ x_in_feet: 15, y_in_feet: 5 });
    });

    test("uses whole feet on a sketch", () => {
        expect(sketch.spaceAt(new MapVector(12.4, 9.9), 5)).toEqual({ x_in_feet: 12, y_in_feet: 10 });
        expect(sketch.middleOf({ x_in_feet: 12, y_in_feet: 10 }, 5)).toEqual(new MapVector(12, 10));
    });

    test("never leaves the battlefield", () => {
        expect(grid.spaceAt(new MapVector(500, -20), 5)).toEqual({ x_in_feet: 95, y_in_feet: 0 });
        expect(sketch.spaceAt(new MapVector(500, 500), 5)).toEqual({ x_in_feet: 90, y_in_feet: 60 });
    });
});

describe("BattlefieldCamera", () => {
    test("keeps the point under the pointer in place while zooming", () => {
        const camera: BattlefieldCamera = new BattlefieldCamera(new MapVector(0, 0), 100, 50);
        const zoomedCamera: BattlefieldCamera = camera.zoomedAt(new MapVector(25, 25), 0.5, grid);

        expect(zoomedCamera.widthInFeet).toBe(50);
        expect((25 - zoomedCamera.corner.x) / zoomedCamera.widthInFeet).toBeCloseTo(0.25);
        expect((25 - zoomedCamera.corner.y) / zoomedCamera.heightInFeet).toBeCloseTo(0.5);
    });
});

describe("MapCalibration", () => {
    test("scales the image until the box covers its squares and meets the grid", () => {
        const placement: MapPlacement = {
            image_id: "image",
            left_in_feet: 0,
            top_in_feet: 0,
            width_in_feet: 100,
            height_in_feet: 50,
        };
        const calibratedPlacement: MapPlacement = new MapCalibration(placement).fitBox(
            new MapVector(3, 3),
            new MapVector(11, 11),
            2,
        );

        const scale: number = calibratedPlacement.width_in_feet / placement.width_in_feet;
        const boxLeft: number = calibratedPlacement.left_in_feet + 3 * scale;
        const boxRight: number = calibratedPlacement.left_in_feet + 11 * scale;
        expect(scale).toBeCloseTo(1.25);
        expect(boxRight - boxLeft).toBeCloseTo(10);
        expect(boxLeft % 5).toBeCloseTo(0);
        expect(calibratedPlacement.height_in_feet).toBeCloseTo(62.5);
    });

    test("the battlefield can take the size of the map", () => {
        const calibration: MapCalibration = new MapCalibration({
            image_id: "image",
            left_in_feet: -2.3,
            top_in_feet: -1.1,
            width_in_feet: 102.3,
            height_in_feet: 53,
        });
        expect(calibration.battlefieldInside(true)).toEqual({ grid: { columns: 20, rows: 10 } });
        expect(calibration.battlefieldInside(false)).toEqual({
            sketch: { width_in_feet: 100, height_in_feet: 51 },
        });
    });

    test("covers the battlefield's width and keeps the image's proportions", () => {
        expect(MapCalibration.covering("image", 2000, 500, grid)).toEqual({
            image_id: "image",
            left_in_feet: 0,
            top_in_feet: 0,
            width_in_feet: 100,
            height_in_feet: 25,
        });
    });
});

describe("AreaOutline", () => {
    const space: OccupiedSpace = { position: { x_in_feet: 20, y_in_feet: 20 }, side_in_feet: 5 };

    test("a cone is as wide at its end as it is long", () => {
        const outline: AreaOutline = new AreaOutline({ cone: { length_in_feet: 20 } }, sketch);
        expect(outline.from(space, new MapVector(50, 20))).toBe("M 20 20 L 40 30 L 40 10 Z");
    });

    test("a line starts at its user", () => {
        const outline: AreaOutline = new AreaOutline({ line: { length_in_feet: 30, width_in_feet: 4 } }, sketch);
        expect(outline.from(space, new MapVector(20, 50))).toBe("M 18 20 L 18 50 L 22 50 L 22 20 Z");
    });

    test("an emanation reaches every square within its distance on a grid", () => {
        const outline: AreaOutline = new AreaOutline({ emanation: { radius_in_feet: 10 } }, grid);
        expect(outline.around(space)).toBe("M 10 10 L 35 10 L 35 35 L 10 35 Z");
        expect(outline.placed({ around_source: { source_space: space } })).toBe(outline.around(space));
    });

    test("a wall on a grid covers its first square completely", () => {
        const outline: AreaOutline = new AreaOutline({ wall: { length_in_feet: 30, width_in_feet: 5 } }, grid);
        const path: string = outline.placed({
            along_wall: { start: { x_in_feet: 20, y_in_feet: 20 }, toward: { x_in_feet: 25, y_in_feet: 20 } },
        });
        expect(path).toBe("M 20 25 L 50 25 L 50 20 L 20 20 Z");
    });
});

describe("AimPlanner", () => {
    const wallTool: AimTool = {
        kind: "aim",
        combatantID: 1,
        name: "Wall of Fire",
        action: { kind: "spell", spellIndex: 0, castingLevel: 4 },
        targeting: { area: { shape: { wall: { length_in_feet: 60, width_in_feet: 5 } }, is_sparing_allies: false } },
        normalRangeInFeet: 120,
        longestRangeInFeet: 120,
        maximumCount: 1,
        chosenTargetIDs: [],
        wallStart: null,
    };

    test("a wall is aimed with two clicks", () => {
        expect(AimPlanner.isWaitingForWallStart(wallTool)).toBe(true);
        expect(AimPlanner.aimAt(wallTool, grid, new MapVector(12, 12), 5)).toBeNull();

        const startedTool: AimTool = { ...wallTool, wallStart: { x_in_feet: 10, y_in_feet: 10 } };
        expect(AimPlanner.isWaitingForWallStart(startedTool)).toBe(false);
        expect(AimPlanner.aimAt(startedTool, grid, new MapVector(12, 12), 5)).toBeNull();
        expect(AimPlanner.aimAt(startedTool, grid, new MapVector(33, 12), 5)).toEqual({
            wall: { start: { x_in_feet: 10, y_in_feet: 10 }, toward: { x_in_feet: 30, y_in_feet: 10 } },
        });
    });

    test("a large creature teleports to the space around the pointer", () => {
        const teleportTool: AimTool = { ...wallTool, name: "Teleport", targeting: "space" };
        const aim: ActionAim | null = AimPlanner.aimAt(teleportTool, grid, new MapVector(30, 30), 10);
        expect(aim).toEqual({ space: { position: { x_in_feet: 25, y_in_feet: 25 } } });
    });
});
