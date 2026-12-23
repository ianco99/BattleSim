import type { ReactElement } from "react";
import type { CombatantSheet } from "../../protocol/generated/CombatantSheet";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { RepeatableSpellView } from "../../protocol/generated/RepeatableSpellView";
import type { SpellSheet } from "../../protocol/generated/SpellSheet";
import type { TurnView } from "../../protocol/generated/TurnView";
import { ActionPrice } from "./ActionPrice";
import { useRoom, type OpenRoom } from "./RoomContext";

export interface SpellRepeatButtonsProperties {
    combatant: CombatantView;
    sheet: CombatantSheet;
    turn: TurnView | null;
}

export function SpellRepeatButtons(properties: SpellRepeatButtonsProperties): ReactElement | null {
    const { toolStore }: OpenRoom = useRoom();
    const combatant: CombatantView = properties.combatant;
    const repeatableSpells: RepeatableSpellView[] = combatant.private?.repeatable_spells ?? [];
    if (repeatableSpells.length === 0)
        return null;

    function canRepeat(repeatableSpell: RepeatableSpellView): boolean {
        if (properties.turn === null)
            return true;
        return repeatableSpell.is_ready && new ActionPrice(repeatableSpell.cost).canBePaidIn(properties.turn);
    }

    function repeat(spell: SpellSheet, repeatableSpell: RepeatableSpellView): void {
        if (spell.repeat?.targets === "same") {
            void toolStore.submit({
                repeat_spell: {
                    caster_id: combatant.id,
                    spell_index: spell.spell_index,
                    aim: { creatures: { target_ids: repeatableSpell.last_target_ids } },
                },
            });
            return;
        }
        toolStore.startAiming({
            combatantID: combatant.id,
            name: spell.name,
            action: { kind: "spell_repeat", spellIndex: spell.spell_index },
            targeting: spell.targeting,
            normalRangeInFeet: spell.range_in_feet,
            longestRangeInFeet: spell.range_in_feet,
            maximumCount: 1,
        });
    }

    return (
        <div className="button-row">
            {repeatableSpells.map((repeatableSpell: RepeatableSpellView) => {
                const spell: SpellSheet | undefined = properties.sheet.stat_block.spells.find(
                    (candidate: SpellSheet) => candidate.spell_index === repeatableSpell.spell_index,
                );
                if (spell === undefined)
                    return null;
                return (
                    <button
                        key={spell.spell_index}
                        type="button"
                        className="attack small"
                        disabled={!canRepeat(repeatableSpell)}
                        title={
                            repeatableSpell.is_ready
                                ? "The spell is still active: using it again costs no spell slot"
                                : "From the next turn on"
                        }
                        onClick={(): void => repeat(spell, repeatableSpell)}
                    >
                        Use {spell.name} ({new ActionPrice(repeatableSpell.cost).description})
                    </button>
                );
            })}
        </div>
    );
}
