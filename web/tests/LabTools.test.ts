import { describe, expect, test } from "vitest";
import { BattlefieldGeometry } from "../src/features/battlefield/BattlefieldGeometry";
import { MapBox } from "../src/features/battlefield/MapBox";
import { MapVector } from "../src/features/battlefield/MapVector";
import { RulerMeasurement } from "../src/features/battlefield/RulerMeasurement";
import { TemplatePlanner } from "../src/features/battlefield/TemplatePlanner";
import { DiceText } from "../src/features/room/DiceText";
import { ImprovisedEffect } from "../src/features/room/ImprovisedEffect";
import type { TemplateTool } from "../src/features/room/TableTool";
import { WrittenNumber } from "../src/features/room/WrittenNumber";
import type { OccupiedSpace } from "../src/protocol/generated/OccupiedSpace";

const grid: BattlefieldGeometry = new BattlefieldGeometry({ grid: { columns: 20, rows: 10 } });
const sketch: BattlefieldGeometry = new BattlefieldGeometry({ sketch: { width_in_feet: 90, height_in_feet: 60 } });

describe("RulerMeasurement", () => {
    test("counts diagonals as 5 ft on a grid and adds up the legs", () => {
        const corners: MapVector[] = [new MapVector(2.5, 2.5), new MapVector(17.5, 12.5), new MapVector(17.5, 32.5)];
        const measurement: RulerMeasurement = new RulerMeasurement(corners, grid);
        expect(measurement.totalInFeet).toBe(35);
        expect(measurement.label()).toBe("35 ft (15 + 20)");
    });

    test("measures straight lines on a sketch", () => {
        const measurement: RulerMeasurement = new RulerMeasurement(
            [new MapVector(0, 0), new MapVector(30, 40)],
            sketch,
        );
        expect(measurement.label()).toBe("50 ft");
    });
});

describe("TemplatePlanner", () => {
    const emptySpace: OccupiedSpace = { position: { x_in_feet: 20, y_in_feet: 20 }, side_in_feet: 5 };

    function toolWith(change: Partial<TemplateTool>): TemplateTool {
        return {
            kind: "template",
            shape: { sphere: { radius_in_feet: 20 } },
            sourceSpace: null,
            placement: null,
            ...change,
        };
    }

    test("centers a circle on the nearest corner", () => {
        expect(TemplatePlanner.placementAt(toolWith({}), grid, new MapVector(21, 24), emptySpace)).toEqual({
            at_point: { center: { x_in_feet: 20, y_in_feet: 25 } },
        });
    });

    test("a cone needs a start and a direction away from it", () => {
        const cone: TemplateTool = toolWith({ shape: { cone: { length_in_feet: 15 } } });
        expect(TemplatePlanner.isWaitingForSource(cone)).toBe(true);

        const startedCone: TemplateTool = { ...cone, sourceSpace: emptySpace };
        expect(TemplatePlanner.placementAt(startedCone, grid, new MapVector(22, 22), emptySpace)).toBeNull();
        expect(TemplatePlanner.placementAt(startedCone, grid, new MapVector(41, 22), emptySpace)).toEqual({
            from_source: { source_space: emptySpace, toward: { x_in_feet: 40, y_in_feet: 20 } },
        });
    });

    test("keeps its size when the shape changes", () => {
        const shape = TemplatePlanner.createShape("line", TemplatePlanner.sizeOf({ sphere: { radius_in_feet: 60 } }), 5);
        expect(shape).toEqual({ line: { length_in_feet: 60, width_in_feet: 5 } });
        expect(TemplatePlanner.kindOf(shape)).toBe("line");
    });
});

describe("MapBox", () => {
    test("contains points whichever corner came first", () => {
        const box: MapBox = new MapBox(new MapVector(30, 20), new MapVector(10, 5));
        expect(box.contains(new MapVector(20, 10))).toBe(true);
        expect(box.contains(new MapVector(31, 10))).toBe(false);
    });
});

describe("WrittenNumber", () => {
    test("tells changes from exact numbers", () => {
        expect(WrittenNumber.read("-12")?.appliedTo(30)).toBe(18);
        expect(WrittenNumber.read("−12")?.appliedTo(5)).toBe(0);
        expect(WrittenNumber.read("+ 8")?.appliedTo(30)).toBe(38);
        expect(WrittenNumber.read("30")?.appliedTo(7)).toBe(30);
        expect(WrittenNumber.read("a few")).toBeNull();
    });
});

describe("DiceText", () => {
    test("accepts what the server can read", () => {
        for (const text of ["d20", "2d6 + 3", "10D10-1", "100d6", "15"])
            expect(DiceText.isUsable(text)).toBe(true);
        for (const text of ["", "0d6", "d", "2d0", "101d6", "2d6+1d4", "six"])
            expect(DiceText.isUsable(text)).toBe(false);
    });
});

describe("ImprovisedEffect", () => {
    test("puts the harm behind the saving throw and leaves healing out of it", () => {
        const effect: ImprovisedEffect = new ImprovisedEffect({
            ...ImprovisedEffect.initialChoices,
            damageDice: "6d6",
            condition: "prone",
            healingDice: "1d4",
        });
        expect(effect.isUsable()).toBe(true);
        expect(effect.effects()).toEqual([
            {
                require_saving_throw: {
                    saving_throw: { ability: "dexterity", difficulty_class: 13 },
                    failure_effects: [
                        { damage: { dice: "6d6", damage_type: "bludgeoning" } },
                        { apply_condition: { condition: "prone", duration: "until_removed" } },
                    ],
                    is_damage_halved_on_success: true,
                },
            },
            { heal: { dice: "1d4" } },
        ]);
    });

    test("needs something to happen", () => {
        const nothing: ImprovisedEffect = new ImprovisedEffect({ ...ImprovisedEffect.initialChoices, damageDice: "" });
        expect(nothing.isUsable()).toBe(false);
        const unreadable: ImprovisedEffect = new ImprovisedEffect({
            ...ImprovisedEffect.initialChoices,
            damageDice: "lots",
        });
        expect(unreadable.isUsable()).toBe(false);
    });
});
