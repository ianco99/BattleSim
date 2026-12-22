import { describe, expect, test } from "vitest";
import { AreaOutline } from "../src/features/battlefield/AreaOutline";
import { BattlefieldCamera } from "../src/features/battlefield/BattlefieldCamera";
import { BattlefieldGeometry } from "../src/features/battlefield/BattlefieldGeometry";
import { MapCalibration } from "../src/features/battlefield/MapCalibration";
import { MapVector } from "../src/features/battlefield/MapVector";
import type { MapPlacement } from "../src/protocol/generated/MapPlacement";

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
    test("a cone is as wide at its end as it is long", () => {
        const path: string = new AreaOutline({ cone: { length_in_feet: 20 } }).pathFrom(
            new MapVector(0, 0),
            new MapVector(50, 0),
            0,
        );
        expect(path).toBe("M 0 0 L 20 10 L 20 -10 Z");
    });

    test("a line starts at its user", () => {
        const path: string = new AreaOutline({ line: { length_in_feet: 30, width_in_feet: 4 } }).pathFrom(
            new MapVector(5, 5),
            new MapVector(5, 50),
            0,
        );
        expect(path).toBe("M 3 5 L 3 35 L 7 35 L 7 5 Z");
    });
});
