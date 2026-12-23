import type { CombatantView } from "../src/protocol/generated/CombatantView";
import type { LogLine } from "../src/protocol/generated/LogLine";
import type { ServerMessage } from "../src/protocol/generated/ServerMessage";
import type { TableView } from "../src/protocol/generated/TableView";

export class SampleTable {
    public static view(change: Partial<TableView>): TableView {
        return {
            edition: "srd-5.2",
            phase: "in_progress",
            round: 1,
            step_number: 1,
            turn_order: [],
            active_turns: [],
            decision: null,
            combatants: [],
            areas: [],
            battlefield: { grid: { columns: 24, rows: 16 } },
            map_placement: null,
            members: [],
            claim_requests: [],
            is_claiming_enabled: false,
            are_hit_points_visible: false,
            is_automatic_play_paused: false,
            is_field_of_view_hiding_enabled: false,
            is_ending_automatic: true,
            is_curtain_drawn: false,
            can_players_move_freely: true,
            away_combatants: [],
            scenes: [],
            undo_label: null,
            redo_label: null,
            ...change,
        };
    }

    public static combatant(id: number, change: Partial<CombatantView>): CombatantView {
        return {
            id,
            name: `Combatant ${id}`,
            side_id: 0,
            size: "medium",
            space_side_in_feet: 5,
            position: { x_in_feet: 0, y_in_feet: 0 },
            life_state: "alive",
            health: "unharmed",
            controller: "dungeon_master",
            is_concealed: false,
            is_hiding: false,
            is_dodging: false,
            conditions: [],
            active_effects: [],
            initiative_total: null,
            private: null,
            ...change,
        };
    }

    public static logLine(sequence: number): LogLine {
        return { sequence, step_number: 1, kind: "attack", text: `line ${sequence}` };
    }

    public static welcome(lines: LogLine[], isContinued: boolean): ServerMessage {
        return {
            type: "welcome",
            member: { user_id: 7, username: "someone", role: "player" },
            room: { id: 3, name: "Sample room", invite_code: null },
            table: SampleTable.view({}),
            sheets: [],
            log: {
                version: 1,
                is_continued: isContinued,
                next_sequence: (lines[lines.length - 1]?.sequence ?? 0) + 1,
                lines,
            },
            strokes: [],
        };
    }
}
