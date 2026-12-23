import type { MapVector } from "../battlefield/MapVector";
import type { ActionAim } from "../../protocol/generated/ActionAim";
import type { AreaPlacement } from "../../protocol/generated/AreaPlacement";
import type { AreaShape } from "../../protocol/generated/AreaShape";
import type { Intent } from "../../protocol/generated/Intent";
import type { SpecialActionSheet } from "../../protocol/generated/SpecialActionSheet";
import type { Position } from "../../protocol/generated/Position";
import type { Preview } from "../../protocol/generated/Preview";
import type { PreviewRequest } from "../../protocol/generated/PreviewRequest";
import type { RoomConnection } from "../../services/RoomConnection";
import { Store } from "../../services/Store";
import type { AimRequest, AimTool, DrawTool, MeasureTool, MoveTool, TableTool, TemplateTool } from "./TableTool";

export interface RefusedIntent {
    intent: Intent;
    problem: string;
}

export type SidePanel = "table" | "scenes" | "combatant" | "log";

export interface TableToolState {
    panel: SidePanel;
    tool: TableTool;
    selectedCombatantID: number | null;
    selectedCombatantIDs: readonly number[];
    isIgnoringLimits: boolean;
    refusedIntent: RefusedIntent | null;
    preview: Preview | null;
}

export class TableToolStore extends Store<TableToolState> {
    private static readonly intentsBoundToTheirMoment: readonly string[] = [
        "cast_reaction_spell",
        "decline_reaction",
        "end_turn",
        "parry",
        "take_opportunity_attack",
        "take_readied_attack",
        "take_readied_move",
    ];

    private readonly roomConnection: RoomConnection;
    private lastTemplateShape: AreaShape = { sphere: { radius_in_feet: 20 } };
    private lastDrawTool: DrawTool = {
        kind: "draw",
        strokeKind: "freehand",
        color: "#ebe8e1",
        widthInFeet: 0.6,
        isFilled: false,
    };
    private isPreviewPending: boolean = false;
    private nextPreviewRequest: PreviewRequest | null = null;

    public constructor(roomConnection: RoomConnection) {
        super({
            panel: "table",
            tool: { kind: "select" },
            selectedCombatantID: null,
            selectedCombatantIDs: [],
            isIgnoringLimits: false,
            refusedIntent: null,
            preview: null,
        });
        this.roomConnection = roomConnection;
    }

    public showPanel(panel: SidePanel): void {
        this.setState({ ...this.getState(), panel });
    }

    public inspect(combatantID: number): void {
        this.select(combatantID);
        this.showPanel("combatant");
    }

    public select(combatantID: number | null): void {
        this.selectTogether(combatantID === null ? [] : [combatantID]);
    }

    public selectTogether(combatantIDs: readonly number[]): void {
        this.setState({
            ...this.getState(),
            selectedCombatantID: combatantIDs[combatantIDs.length - 1] ?? null,
            selectedCombatantIDs: combatantIDs,
        });
    }

    public toggleSelected(combatantID: number): void {
        const selectedCombatantIDs: readonly number[] = this.getState().selectedCombatantIDs;
        this.selectTogether(
            selectedCombatantIDs.includes(combatantID)
                ? selectedCombatantIDs.filter((selectedID: number) => selectedID !== combatantID)
                : [...selectedCombatantIDs, combatantID],
        );
    }

    public ignoreLimits(isIgnoringLimits: boolean): void {
        this.setState({ ...this.getState(), isIgnoringLimits });
        this.cancel();
    }

    public use(tool: TableTool): void {
        this.nextPreviewRequest = null;
        this.setState({ ...this.getState(), tool, preview: null });
    }

    public cancel(): void {
        this.use({ kind: "select" });
    }

    public measure(corners: readonly MapVector[]): void {
        this.use({ kind: "measure", corners, isFinished: false });
    }

    public finishMeasuring(tool: MeasureTool, lastCorner: MapVector): void {
        const corners: readonly MapVector[] = [...tool.corners, lastCorner];
        this.use({ kind: "measure", corners, isFinished: true });
        this.roomConnection.point({
            ruler: {
                points: corners.map((corner: MapVector) => ({ x_in_feet: corner.x, y_in_feet: corner.y })),
            },
        });
    }

    public startTemplate(): void {
        this.use({ kind: "template", shape: this.lastTemplateShape, sourceSpace: null, placement: null });
    }

    public changeTemplate(tool: TemplateTool, shape: AreaShape): void {
        const isSameKind: boolean = Object.keys(shape)[0] === Object.keys(tool.shape)[0];
        this.lastTemplateShape = shape;
        if (!isSameKind)
            this.startTemplate();
        else if (tool.placement === null)
            this.use({ ...tool, shape });
        else
            this.placeTemplate({ ...tool, shape }, tool.placement);
    }

    public previewTemplate(tool: TemplateTool, placement: AreaPlacement): void {
        this.requestPreview({ template: { shape: tool.shape, placement } });
    }

    public placeTemplate(tool: TemplateTool, placement: AreaPlacement): void {
        const placedTool: TemplateTool = { ...tool, placement };
        this.use(placedTool);
        this.previewTemplate(placedTool, placement);
    }

    public startAiming(request: AimRequest): void {
        this.use({ ...request, kind: "aim", chosenTargetIDs: [], wallStart: null });
    }

    public useSpecialAction(combatantID: number, specialAction: SpecialActionSheet): void {
        if (specialAction.targeting === "self") {
            void this.submit({
                use_special_action: {
                    combatant_id: combatantID,
                    special_action_index: specialAction.special_action_index,
                    aim: "oneself",
                },
            });
            return;
        }
        this.startAiming({
            combatantID,
            name: specialAction.name,
            action: { kind: "special_action", specialActionIndex: specialAction.special_action_index },
            targeting: specialAction.targeting,
            normalRangeInFeet: specialAction.range_in_feet,
            longestRangeInFeet: specialAction.range_in_feet,
            maximumCount:
                typeof specialAction.targeting === "object" && "creatures" in specialAction.targeting
                    ? specialAction.targeting.creatures.count
                    : 1,
        });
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
        this.lastDrawTool = { ...this.lastDrawTool, ...change };
        this.use(this.lastDrawTool);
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
        else if (tool.action.kind === "spell_repeat")
            this.requestPreview({
                spell_repeat: { combatant_id: tool.combatantID, spell_index: tool.action.spellIndex, aim },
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
            case "stabilize":
                await this.submit({ stabilize: { combatant_id: tool.combatantID, target_id: targetID } });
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
            case "spell_repeat":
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
        else if (tool.action.kind === "spell_repeat")
            await this.submit({
                repeat_spell: { caster_id: tool.combatantID, spell_index: tool.action.spellIndex, aim },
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
        const canIgnoreLimits: boolean = !TableToolStore.isBoundToItsMoment(intent);
        const isFree: boolean = canIgnoreLimits && this.getState().isIgnoringLimits;
        const isAccepted: boolean = isFree
            ? await this.roomConnection.command({ act_freely: { intent } })
            : await this.roomConnection.request({ submit_intent: { intent } });
        const problem: string | null = this.roomConnection.getState().problem;
        const refusedIntent: RefusedIntent | null =
            isAccepted || isFree || !canIgnoreLimits || problem === null ? null : { intent, problem };
        this.setState({ ...this.getState(), refusedIntent });
        if (isAccepted && this.getState().tool === toolAtSubmission)
            this.cancel();
    }

    public async submitAnyway(refusedIntent: RefusedIntent): Promise<void> {
        this.setState({ ...this.getState(), refusedIntent: null });
        this.roomConnection.dismissProblem();
        const isAccepted: boolean = await this.roomConnection.command({
            act_freely: { intent: refusedIntent.intent },
        });
        if (isAccepted)
            this.cancel();
    }

    private static isBoundToItsMoment(intent: Intent): boolean {
        const name: string = Object.keys(intent)[0] ?? "";
        return TableToolStore.intentsBoundToTheirMoment.includes(name);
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
            const preview: Preview | null = await this.roomConnection.preview(
                previewRequest,
                this.getState().isIgnoringLimits,
            );
            if (this.getState().tool === toolAtRequest)
                this.setState({ ...this.getState(), preview });
        }
        this.isPreviewPending = false;
    }
}
