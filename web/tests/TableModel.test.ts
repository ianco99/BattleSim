import { describe, expect, test } from "vitest";
import { TableModel } from "../src/features/room/TableModel";
import { TurnOrderDraft } from "../src/features/room/TurnOrderDraft";
import type { CombatantSheet } from "../src/protocol/generated/CombatantSheet";
import type { CombatantView } from "../src/protocol/generated/CombatantView";
import type { RoomRole } from "../src/protocol/generated/RoomRole";
import type { TurnView } from "../src/protocol/generated/TurnView";
import { SampleTable } from "./SampleTable";

function turnOf(combatantID: number): TurnView {
    return {
        combatant_id: combatantID,
        has_used_action: false,
        has_used_bonus_action: false,
        has_attacked: false,
        has_disengaged: false,
        remaining_movement_in_feet: 30,
        remaining_attacks: "",
    };
}

function modelOf(
    role: RoomRole,
    combatants: CombatantView[],
    activeTurns: TurnView[],
    sheets: CombatantSheet[] = [],
): TableModel {
    return new TableModel({
        member: { user_id: 7, username: "someone", role },
        room: { id: 3, name: "Sample room", invite_code: null },
        table: SampleTable.view({ combatants, active_turns: activeTurns }),
        sheets,
        logLines: [],
        strokes: [],
    });
}

const goblin: CombatantView = SampleTable.combatant(1, { controller: "automatic" });
const ogre: CombatantView = SampleTable.combatant(2, {});
const hero: CombatantView = SampleTable.combatant(3, { controller: { player: { user_id: 7 } } });
const otherHero: CombatantView = SampleTable.combatant(4, { controller: { player: { user_id: 8 } } });
const everyone: CombatantView[] = [goblin, ogre, hero, otherHero];

describe("TableModel", () => {
    test("a player acts only with what they play", () => {
        const model: TableModel = modelOf("player", everyone, [turnOf(3)]);

        expect(everyone.filter((combatant: CombatantView) => model.canControl(combatant))).toEqual([hero]);
        expect(model.findActor(null, false)).toBe(hero);
        expect(modelOf("player", everyone, [turnOf(4)]).findActor(4, false)).toBeNull();
    });

    test("the DM acts for a player only after selecting that combatant", () => {
        const model: TableModel = modelOf("dungeon_master", everyone, [turnOf(4)]);

        expect(model.findActor(null, false)).toBeNull();
        expect(model.findActor(4, false)).toBe(otherHero);
    });

    test("legendary actions are offered while another creature acts", () => {
        const sheets: CombatantSheet[] = [
            SampleTable.sheet(1, [SampleTable.legendaryAction(0, 1)]),
            SampleTable.sheet(2, [SampleTable.legendaryAction(0, 1), SampleTable.legendaryAction(1, 2)]),
            SampleTable.sheet(3, []),
        ];

        expect(modelOf("dungeon_master", everyone, [turnOf(3)], sheets).legendaryCombatants()).toEqual([goblin, ogre]);
        expect(modelOf("dungeon_master", everyone, [turnOf(2)], sheets).legendaryCombatants()).toEqual([goblin]);
        expect(modelOf("player", everyone, [turnOf(4)], sheets).legendaryCombatants()).toEqual([]);
    });

    test("every readied action is listed until it is used", () => {
        const readiedGoblin: CombatantView = SampleTable.combatant(5, {
            private: SampleTable.privateView({
                readied_action: { trigger: "the door opens", response: "move" },
            }),
        });

        expect(modelOf("dungeon_master", [ogre, readiedGoblin], [turnOf(2)], []).readiedCombatants()).toEqual([
            readiedGoblin,
        ]);
        expect(modelOf("dungeon_master", everyone, [turnOf(2)], []).readiedCombatants()).toEqual([]);
    });

    test("in a shared turn the selected combatant acts", () => {
        const model: TableModel = modelOf("dungeon_master", everyone, [turnOf(1), turnOf(2)]);

        expect(model.findActor(null, false)).toBe(ogre);
        expect(model.findActor(1, false)).toBe(goblin);
    });

    test("initials keep the number of numbered monsters", () => {
        expect(TableModel.initialsOf("Goblin Warrior 2")).toBe("GW2");
    });
});

describe("TurnOrderDraft", () => {
    const draft: TurnOrderDraft = new TurnOrderDraft([[1], [2], [3, 4]]);

    test("moves, joins and splits slots", () => {
        expect(draft.withSlotMovedUp(1).slots).toEqual([[2], [1], [3, 4]]);
        expect(draft.withSlotJoinedToPrevious(1).slots).toEqual([[1, 2], [3, 4]]);
        expect(draft.withSlotSplit(2).slots).toEqual([[1], [2], [3], [4]]);
    });
});
