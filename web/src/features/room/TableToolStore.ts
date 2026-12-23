import type { ActionAim } from "../../protocol/generated/ActionAim";
import type { Intent } from "../../protocol/generated/Intent";
import type { Position } from "../../protocol/generated/Position";
import type { Preview } from "../../protocol/generated/Preview";
import type { PreviewRequest } from "../../protocol/generated/PreviewRequest";
import type { RoomConnection } from "../../services/RoomConnection";
import { Store } from "../../services/Store";
import type { AimRequest, AimTool, DrawTool, MoveTool, TableTool } from "./TableTool";

export interface TableToolState {
    tool: TableTool;
    selectedCombatantID: number | null;
    preview: Preview | null;
}

export class TableToolStore extends Store<TableToolState> {
    private readonly roomConnection: RoomConnection;
    private isPreviewPending: boolean = false;
    private nextPreviewRequest: PreviewRequest | null = null;

    public constructor(roomConnection: RoomConnection) {
        super({ tool: { kind: "select" }, selectedCombatantID: null, preview: null });
        this.roomConnection = roomConnection;
    }

    public select(combatantID: number | null): void {
        this.setState({ ...this.getState(), selectedCombatantID: combatantID });
    }

    public use(tool: TableTool): void {
        this.nextPreviewRequest = null;
        this.setState({ ...this.getState(), tool, preview: null });
    }

    public cancel(): void {
        this.use({ kind: "select" });
    }

    public startAiming(request: AimRequest): void {
        this.use({ ...request, kind: "aim", chosenTargetIDs: [], wallStart: null });
    }

    public startWall(tool: AimTool, wallStart: Position): void {
        this.use({ ...tool, wallStart });
    }

    public startMoving(combatantID: number): void {
        this.use({ kind: "move", combatantID, waypoints: [], aggressiveTargetID: null, isReadied: false });
    }

    public startReadiedMove(combatantID: number): void {
        this.use({ kind: "move", combatantID, waypoints: [], aggressiveTargetID: null, isReadied: true });
    }

    public draw(change: Partial<Omit<DrawTool, "kind">>): void {
        const tool: TableTool = this.getState().tool;
        const drawTool: DrawTool =
            tool.kind === "draw"
                ? tool
                : { kind: "draw", strokeKind: "freehand", color: "#ebe8e1", widthInFeet: 0.6, isFilled: false };
        this.use({ ...drawTool, ...change });
    }

    public previewMove(tool: MoveTool, destination: Position): void {
        if (tool.aggressiveTargetID !== null || tool.isReadied)
            return;
        this.requestPreview({
            move: { combatant_id: tool.combatantID, waypoints: [...tool.waypoints, destination] },
        });
    }

    public previewAim(tool: AimTool, aim: ActionAim): void {
        if (tool.action.kind === "spell")
            this.requestPreview({
                spell: {
                    combatant_id: tool.combatantID,
                    spell_index: tool.action.spellIndex,
                    casting_level: tool.action.castingLevel,
                    aim,
                },
            });
        else if (tool.action.kind === "special_action")
            this.requestPreview({
                special_action: {
                    combatant_id: tool.combatantID,
                    special_action_index: tool.action.specialActionIndex,
                    aim,
                },
            });
        else if (tool.action.kind === "move_area")
            this.requestPreview({
                move_area: { combatant_id: tool.combatantID, area_id: tool.action.areaID, aim },
            });
    }

    public addWaypoint(tool: MoveTool, waypoint: Position): void {
        this.use({ ...tool, waypoints: [...tool.waypoints, waypoint] });
    }

    public async finishMove(tool: MoveTool, destination: Position): Promise<void> {
        const waypoints: Position[] = [...tool.waypoints, destination];
        if (tool.isReadied)
            await this.submit({ take_readied_move: { combatant_id: tool.combatantID, waypoints } });
        else if (tool.aggressiveTargetID !== null)
            await this.submit({
                move_aggressively: {
                    combatant_id: tool.combatantID,
                    target_id: tool.aggressiveTargetID,
                    waypoints,
                },
            });
        else
            await this.submit({ move: { combatant_id: tool.combatantID, waypoints } });
    }

    public async chooseTarget(tool: AimTool, targetID: number): Promise<void> {
        switch (tool.action.kind) {
            case "attack":
                await this.submit({
                    attack: {
                        attacker_id: tool.combatantID,
                        target_id: targetID,
                        attack_index: tool.action.attackIndex,
                    },
                });
                break;
            case "help":
                await this.submit({
                    help: {
                        combatant_id: tool.combatantID,
                        target_id: targetID,
                        action_cost: tool.action.isBonusAction ? "bonus_action" : "action",
                    },
                });
                break;
            case "maneuver":
                await this.submit({
                    perform_maneuver: {
                        combatant_id: tool.combatantID,
                        target_id: targetID,
                        maneuver: tool.action.maneuver,
                    },
                });
                break;
            case "readied_attack":
                await this.submit({ take_readied_attack: { combatant_id: tool.combatantID, target_id: targetID } });
                break;
            case "aggressive_move":
                this.use({
                    kind: "move",
                    combatantID: tool.combatantID,
                    waypoints: [],
                    aggressiveTargetID: targetID,
                    isReadied: false,
                });
                break;
            case "special_action":
            case "spell":
                await this.addTarget(tool, targetID);
                break;
            case "move_area":
                break;
        }
    }

    public async confirmAim(tool: AimTool, aim: ActionAim): Promise<void> {
        if (tool.action.kind === "spell")
            await this.submit({
                cast_spell: {
                    caster_id: tool.combatantID,
                    spell_index: tool.action.spellIndex,
                    casting_level: tool.action.castingLevel,
                    aim,
                },
            });
        else if (tool.action.kind === "special_action")
            await this.submit({
                use_special_action: {
                    combatant_id: tool.combatantID,
                    special_action_index: tool.action.specialActionIndex,
                    aim,
                },
            });
        else if (tool.action.kind === "move_area")
            await this.submit({
                move_area: { combatant_id: tool.combatantID, area_id: tool.action.areaID, aim },
            });
    }

    public async confirmTargets(tool: AimTool): Promise<void> {
        await this.confirmAim(tool, { creatures: { target_ids: [...tool.chosenTargetIDs] } });
    }

    public async submit(intent: Intent): Promise<void> {
        const toolAtSubmission: TableTool = this.getState().tool;
        const isAccepted: boolean = await this.roomConnection.request({ submit_intent: { intent } });
        if (isAccepted && this.getState().tool === toolAtSubmission)
            this.cancel();
    }

    private async addTarget(tool: AimTool, targetID: number): Promise<void> {
        const canRepeatTargets: boolean =
            typeof tool.targeting === "object" &&
            "creatures" in tool.targeting &&
            tool.targeting.creatures.can_repeat_targets;
        const isChosen: boolean = tool.chosenTargetIDs.includes(targetID);
        const chosenTargetIDs: number[] =
            isChosen && !canRepeatTargets
                ? tool.chosenTargetIDs.filter((chosenID: number) => chosenID !== targetID)
                : [...tool.chosenTargetIDs, targetID];
        const nextTool: AimTool = { ...tool, chosenTargetIDs };
        this.use(nextTool);
        if (chosenTargetIDs.length >= tool.maximumCount)
            await this.confirmTargets(nextTool);
    }

    private requestPreview(previewRequest: PreviewRequest): void {
        this.nextPreviewRequest = previewRequest;
        if (!this.isPreviewPending)
            void this.runPreviews();
    }

    private async runPreviews(): Promise<void> {
        this.isPreviewPending = true;
        while (this.nextPreviewRequest !== null) {
            const previewRequest: PreviewRequest = this.nextPreviewRequest;
            this.nextPreviewRequest = null;
            const toolAtRequest: TableTool = this.getState().tool;
            const preview: Preview | null = await this.roomConnection.preview(previewRequest);
            if (this.getState().tool === toolAtRequest)
                this.setState({ ...this.getState(), preview });
        }
        this.isPreviewPending = false;
    }
}
