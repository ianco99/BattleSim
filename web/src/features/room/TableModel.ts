import type { ActionOption } from "../../protocol/generated/ActionOption";
import type { ActiveEffectView } from "../../protocol/generated/ActiveEffectView";
import type { AreaView } from "../../protocol/generated/AreaView";
import type { CombatantController } from "../../protocol/generated/CombatantController";
import type { CombatantSheet } from "../../protocol/generated/CombatantSheet";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { ConditionView } from "../../protocol/generated/ConditionView";
import type { HealthView } from "../../protocol/generated/HealthView";
import type { MemberView } from "../../protocol/generated/MemberView";
import type { ReactionOfferView } from "../../protocol/generated/ReactionOfferView";
import type { SpecialActionSheet } from "../../protocol/generated/SpecialActionSheet";
import type { TableView } from "../../protocol/generated/TableView";
import type { TurnView } from "../../protocol/generated/TurnView";
import type { RoomContent } from "../../services/RoomConnection";

export class TableModel {
    public static readonly partySideID: number = 0;
    public static readonly legendaryCost: string = "legendary action";
    public static readonly usualSideIDs: readonly number[] = [0, 1, 2, 3];
    private static readonly longestInitials: number = 3;
    private static readonly lastSideWithOwnColor: number = 3;

    public readonly table: TableView;
    public readonly userID: number;
    public readonly isDungeonMaster: boolean;
    public readonly isPlayer: boolean;
    private readonly combatantsByID: ReadonlyMap<number, CombatantView>;
    private readonly sheetsByID: ReadonlyMap<number, CombatantSheet>;

    public constructor(content: RoomContent) {
        this.table = content.table;
        this.userID = content.member.user_id;
        this.isDungeonMaster = content.member.role === "dungeon_master";
        this.isPlayer = content.member.role === "player";

        const combatantsByID: Map<number, CombatantView> = new Map<number, CombatantView>();
        for (const combatant of content.table.combatants)
            combatantsByID.set(combatant.id, combatant);
        this.combatantsByID = combatantsByID;

        const sheetsByID: Map<number, CombatantSheet> = new Map<number, CombatantSheet>();
        for (const sheet of content.sheets)
            sheetsByID.set(sheet.combatant_id, sheet);
        this.sheetsByID = sheetsByID;
    }

    public combatant(combatantID: number | null): CombatantView | null {
        return combatantID === null ? null : (this.combatantsByID.get(combatantID) ?? null);
    }

    public combatantsAmong(combatantIDs: readonly number[]): CombatantView[] {
        const combatants: CombatantView[] = [];
        for (const combatantID of combatantIDs) {
            const combatant: CombatantView | undefined = this.combatantsByID.get(combatantID);
            if (combatant !== undefined)
                combatants.push(combatant);
        }
        return combatants;
    }

    public sheet(combatantID: number): CombatantSheet | null {
        return this.sheetsByID.get(combatantID) ?? null;
    }

    public nameOf(combatantID: number): string {
        return this.combatantsByID.get(combatantID)?.name ?? "Something unseen";
    }

    public nameOfUser(userID: number): string {
        const member: MemberView | undefined = this.table.members.find(
            (candidate: MemberView) => candidate.user_id === userID,
        );
        return member?.username ?? "Someone who left";
    }

    public isInProgress(): boolean {
        return this.table.phase === "in_progress";
    }

    public isEnded(): boolean {
        return typeof this.table.phase === "object";
    }

    public activeTurnOf(combatantID: number): TurnView | null {
        return this.table.active_turns.find((turn: TurnView) => turn.combatant_id === combatantID) ?? null;
    }

    public describeActiveTurn(): string {
        const names: string[] = [];
        for (const turn of this.table.active_turns)
            names.push(this.nameOf(turn.combatant_id));
        if (names.length === 0)
            return "Nobody is acting";
        return names.length === 1 ? `${names[0]} is acting` : `${names.join(" and ")} are acting`;
    }

    public isOwnCombatant(combatant: CombatantView): boolean {
        const controller: CombatantController = combatant.controller;
        if (typeof controller === "object")
            return controller.player.user_id === this.userID;
        return this.isDungeonMaster && controller === "dungeon_master";
    }

    public canControl(combatant: CombatantView): boolean {
        return this.isDungeonMaster || this.isOwnCombatant(combatant);
    }

    public canDrag(combatant: CombatantView): boolean {
        if (this.isDungeonMaster)
            return true;
        const canMoveNow: boolean = this.isInProgress()
            ? this.activeTurnOf(combatant.id) !== null
            : this.table.can_players_move_freely;
        return this.canControl(combatant) && canMoveNow;
    }

    public findActor(selectedCombatantID: number | null, isIgnoringLimits: boolean): CombatantView | null {
        const selected: CombatantView | null = this.combatant(selectedCombatantID);
        const canSelectedAct: boolean =
            selected !== null &&
            this.canControl(selected) &&
            (isIgnoringLimits || this.activeTurnOf(selected.id) !== null);
        if (canSelectedAct)
            return selected;

        for (const turn of this.table.active_turns) {
            const combatant: CombatantView | null = this.combatant(turn.combatant_id);
            if (combatant !== null && this.isOwnCombatant(combatant))
                return combatant;
        }
        return null;
    }

    public legendaryActionsOf(combatantID: number): SpecialActionSheet[] {
        const legendaryActions: SpecialActionSheet[] = [];
        for (const specialAction of this.sheet(combatantID)?.stat_block.special_actions ?? []) {
            if (specialAction.cost === TableModel.legendaryCost)
                legendaryActions.push(specialAction);
        }
        return legendaryActions;
    }

    public readiedCombatants(): CombatantView[] {
        const readiedCombatants: CombatantView[] = [];
        for (const combatant of this.table.combatants) {
            if (combatant.private?.readied_action != null)
                readiedCombatants.push(combatant);
        }
        return readiedCombatants;
    }

    public legendaryCombatants(): CombatantView[] {
        const legendaryCombatants: CombatantView[] = [];
        for (const combatant of this.table.combatants) {
            const isWaiting: boolean = this.activeTurnOf(combatant.id) === null && !TableModel.isDown(combatant);
            if (isWaiting && this.canControl(combatant) && this.legendaryActionsOf(combatant.id).length > 0)
                legendaryCombatants.push(combatant);
        }
        return legendaryCombatants;
    }

    public describeOption(combatantID: number, option: ActionOption): string {
        const sheet: CombatantSheet | null = this.sheet(combatantID);
        if (sheet === null || typeof option === "string")
            return "An improvised action";
        if ("attack" in option)
            return sheet.stat_block.attacks[option.attack.attack_index]?.name ?? "An attack";
        if ("special_action" in option)
            return sheet.stat_block.special_actions[option.special_action.special_action_index]?.name ?? "An action";
        if ("spell" in option)
            return sheet.stat_block.spells[option.spell.spell_index]?.name ?? "A spell";
        return sheet.stat_block.traits[option.trait.trait_index] ?? "A trait";
    }

    public combatantIDsOfSide(sideID: number | null): number[] {
        const combatantIDs: number[] = [];
        for (const combatant of this.table.combatants) {
            if (sideID === null || combatant.side_id === sideID)
                combatantIDs.push(combatant.id);
        }
        return combatantIDs;
    }

    public sideIDs(): number[] {
        const sideIDs: number[] = [];
        for (const combatant of this.table.combatants) {
            if (!sideIDs.includes(combatant.side_id))
                sideIDs.push(combatant.side_id);
        }
        return sideIDs.sort((first: number, second: number) => first - second);
    }

    public movableAreasOf(combatantID: number): AreaView[] {
        return this.table.areas.filter(
            (area: AreaView) => area.source_combatant_id === combatantID && area.movement !== null,
        );
    }

    public combatantsHeldBy(grapplerID: number): CombatantView[] {
        const heldCombatants: CombatantView[] = [];
        for (const combatant of this.table.combatants) {
            const isHeld: boolean = combatant.conditions.some(
                (view: ConditionView): boolean =>
                    typeof view.condition === "object" &&
                    "grappled" in view.condition &&
                    view.condition.grappled.grappler_id === grapplerID,
            );
            if (isHeld)
                heldCombatants.push(combatant);
        }
        return heldCombatants;
    }

    public answerableOffers(): ReactionOfferView[] {
        const offers: ReactionOfferView[] = [];
        for (const offer of this.table.decision?.offers ?? []) {
            const reactor: CombatantView | null = this.combatant(offer.reactor_id);
            if (reactor !== null && this.canControl(reactor) && reactor.controller !== "automatic")
                offers.push(offer);
        }
        return offers;
    }

    public controllerName(combatant: CombatantView): string {
        const controller: CombatantController = combatant.controller;
        if (controller === "dungeon_master")
            return "DM";
        if (controller === "automatic")
            return "Automatic";
        return this.nameOfUser(controller.player.user_id);
    }

    public combatantsInDrawingOrder(selectedCombatantID: number | null): CombatantView[] {
        const layers: [CombatantView[], CombatantView[], CombatantView[]] = [[], [], []];
        for (const combatant of this.table.combatants) {
            if (combatant.id === selectedCombatantID)
                layers[2].push(combatant);
            else if (combatant.life_state === "dead")
                layers[0].push(combatant);
            else
                layers[1].push(combatant);
        }
        return layers.flat();
    }

    public static initialsOf(name: string): string {
        const initials: string[] = [];
        for (const word of name.split(" ")) {
            const isNumber: boolean = /^\d+$/.test(word);
            initials.push(isNumber ? word : word.charAt(0).toUpperCase());
        }
        return initials.join("").slice(0, TableModel.longestInitials);
    }

    public static sideName(sideID: number): string {
        if (sideID === TableModel.partySideID)
            return "Party";
        return sideID === 1 ? "Enemies" : `Side ${sideID + 1}`;
    }

    public static sideClassName(sideID: number): string {
        return `side-${Math.min(sideID, TableModel.lastSideWithOwnColor)}`;
    }

    public static describeEffects(activeEffects: readonly ActiveEffectView[]): string {
        const names: string[] = [];
        for (const activeEffect of activeEffects) {
            if (!names.includes(activeEffect.name))
                names.push(activeEffect.name);
        }
        return names.join(", ");
    }

    public static describeHealth(health: HealthView): string {
        if (typeof health === "string")
            return health.replace("_", " ");
        const temporary: string = health.exact.temporary > 0 ? ` +${health.exact.temporary}` : "";
        return `${health.exact.current}/${health.exact.maximum}${temporary} HP`;
    }

    public static healthFraction(health: HealthView): number {
        if (typeof health === "object")
            return health.exact.maximum === 0 ? 0 : health.exact.current / health.exact.maximum;
        const fractionByDescription: Record<Exclude<HealthView, object>, number> = {
            unharmed: 1,
            wounded: 0.75,
            bloodied: 0.45,
            nearly_down: 0.2,
            down: 0,
        };
        return fractionByDescription[health];
    }

    public static isDown(combatant: CombatantView): boolean {
        return combatant.life_state !== "alive";
    }
}
