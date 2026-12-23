import { expect, test } from "vitest";
import { Proportion } from "../src/features/room/Proportion";

test("a likely range surrounds the measured share", (): void => {
    const proportion: Proportion = new Proportion(50, 100);
    expect(proportion.describe()).toBe("50%");
    expect(proportion.describeLikelyRange()).toBe("40–60%");
});

test("more battles give a narrower range", (): void => {
    expect(new Proportion(500, 1000).describeLikelyRange()).toBe("46–54%");
});

test("winning every battle does not make a side certain to win", (): void => {
    expect(new Proportion(100, 100).describeLikelyRange()).toBe("96–100%");
    expect(new Proportion(0, 100).describeLikelyRange()).toBe("0–4%");
});

test("no battles say nothing", (): void => {
    expect(new Proportion(0, 0).describe()).toBe("0%");
    expect(new Proportion(0, 0).describeLikelyRange()).toBe("unknown");
});
