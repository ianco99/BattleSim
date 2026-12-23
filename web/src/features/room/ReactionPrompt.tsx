import type { ReactElement } from "react";
import type { AttackSheet } from "../../protocol/generated/AttackSheet";
import type { CombatantSheet } from "../../protocol/generated/CombatantSheet";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { DecisionView } from "../../protocol/generated/DecisionView";
import type { ReactionOfferView } from "../../protocol/generated/ReactionOfferView";
import type { SpellSheet } from "../../protocol/generated/SpellSheet";
import { useStore } from "../../services/useStore";
import { useRoom, type OpenRoom } from "./RoomContext";
import { SpellCastingOptions } from "./SpellCastingOptions";
import type { TableTool } from "./TableTool";
import { ToolStatus } from "./ToolStatus";

export function ReactionPrompt(): ReactElement | null {
    const { toolStore, model }: OpenRoom = useRoom();
    const tool: TableTool = useStore(toolStore).tool;
    const decision: DecisionView | null = model.table.decision;
    if (decision === null)
        return null;

    const offers: ReactionOfferView[] = model.answerableOffers();
    if (offers.length === 0)
        return (
            <section className="action-bar is-decision" role="status">
                <h3>Waiting for a reaction…</h3>
            </section>
        );

    return (
        <section className="action-bar is-decision" role="alert">
            {(tool.kind === "move" || tool.kind === "aim") && <ToolStatus />}
            {offers.map((offer: ReactionOfferView) => (
                <ReactionOffer key={offer.reactor_id} decision={decision} offer={offer} />
            ))}
        </section>
    );
}

interface ReactionOfferProperties {
    decision: DecisionView;
    offer: ReactionOfferView;
}

function ReactionOffer(properties: ReactionOfferProperties): ReactElement | null {
    const { toolStore, model }: OpenRoom = useRoom();
    const { decision, offer }: ReactionOfferProperties = properties;
    const reactor: CombatantView | null = model.combatant(offer.reactor_id);
    const sheet: CombatantSheet | null = model.sheet(offer.reactor_id);
    if (reactor === null || sheet === null)
        return null;

    const reactorID: number = reactor.id;
    const options: SpellCastingOptions = new SpellCastingOptions(
        reactor.private?.castable_levels_of_each_spell ?? [],
        false,
    );
    const causeName: string = model.nameOf(decision.cause_id);

    function describeCause(): string {
        if (decision.kind === "opportunity_attack")
            return `${causeName} is leaving ${reactor?.name}'s reach.`;
        if (decision.kind === "interrupted_action")
            return `${reactor?.name} can react. ${decision.interrupted_line ?? `${causeName} is doing something.`}`;
        return `${reactor?.name}'s trigger happened.`;
    }

    function chooseReadiedTarget(): void {
        toolStore.startAiming({
            combatantID: reactorID,
            name: "Readied attack",
            action: { kind: "readied_attack" },
            targeting: {
                creatures: { count: 1, can_repeat_targets: false, is_sight_required: false, creature_type: null },
            },
            normalRangeInFeet: 0,
            longestRangeInFeet: 0,
            maximumCount: 1,
        });
    }

    return (
        <div className="reaction-offer">
            <p>
                {describeCause()} <span className="hint">({model.controllerName(reactor)})</span>
            </p>
            <div className="button-row">
                {sheet.stat_block.attacks
                    .filter((attack: AttackSheet) => offer.attack_indices.includes(attack.attack_index))
                    .map((attack: AttackSheet) => (
                        <button
                            key={attack.attack_index}
                            type="button"
                            className="small"
                            onClick={(): void =>
                                void toolStore.submit({
                                    take_opportunity_attack: {
                                        combatant_id: reactorID,
                                        attack_index: attack.attack_index,
                                    },
                                })
                            }
                        >
                            Attack with {attack.name}
                        </button>
                    ))}
                {offer.parry_bonus !== null && (
                    <button
                        type="button"
                        className="small"
                        onClick={(): void => void toolStore.submit({ parry: { combatant_id: reactorID } })}
                    >
                        Parry (+{offer.parry_bonus} armor class against this attack)
                    </button>
                )}
                {sheet.stat_block.spells
                    .filter((spell: SpellSheet) => offer.spell_indices.includes(spell.spell_index))
                    .flatMap((spell: SpellSheet) =>
                        options.worthwhileLevelsFor(spell).map((level: number) => (
                            <button
                                key={`${spell.spell_index}-${level}`}
                                type="button"
                                className="small"
                                onClick={(): void =>
                                    void toolStore.submit({
                                        cast_reaction_spell: {
                                            caster_id: reactorID,
                                            spell_index: spell.spell_index,
                                            casting_level: level,
                                        },
                                    })
                                }
                            >
                                {spell.name}
                                {level > 0 && ` (level ${level})`}
                            </button>
                        )),
                    )}
                {decision.kind === "readied_action" &&
                    (reactor.private?.readied_action?.response === "move" ? (
                        <button
                            type="button"
                            className="small"
                            onClick={(): void => toolStore.startReadiedMove(reactorID)}
                        >
                            Move now
                        </button>
                    ) : (
                        <button type="button" className="small" onClick={chooseReadiedTarget}>
                            Choose a target
                        </button>
                    ))}
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void => void toolStore.submit({ decline_reaction: { combatant_id: reactorID } })}
                >
                    Let it pass
                </button>
            </div>
        </div>
    );
}
