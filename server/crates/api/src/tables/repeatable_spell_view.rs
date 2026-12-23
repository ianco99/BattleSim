use rules::actions::ActionCost;
use rules::combat::Battle;
use rules::combatants::{Combatant, CombatantID};
use rules::effects::EffectSource;
use serde::Serialize;
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct RepeatableSpellView {
    pub spell_index: usize,
    pub casting_level: u32,
    pub cost: ActionCost,
    pub is_ready: bool,
    pub last_target_ids: Vec<CombatantID>,
}

impl RepeatableSpellView {
    pub fn all_of(combatant: &Combatant, battle: &Battle) -> Vec<RepeatableSpellView> {
        let mut repeatable_spell_views: Vec<RepeatableSpellView> = Vec::new();
        let Some(spellcasting) = combatant.spellcasting() else {
            return repeatable_spell_views;
        };
        for (spell_index, spell) in spellcasting.spells.iter().enumerate() {
            let source: EffectSource = EffectSource::of_spell(combatant.id(), spell_index);
            if let Some(repeat) = spell.repeat
                && let Some(repeatable_spell) =
                    combatant.active_effects().repeatable_spell_from(source)
            {
                repeatable_spell_views.push(RepeatableSpellView {
                    spell_index,
                    casting_level: repeatable_spell.casting_level,
                    cost: repeat.cost,
                    is_ready: battle.round() >= repeatable_spell.first_round,
                    last_target_ids: repeatable_spell.last_target_ids.clone(),
                });
            }
        }
        repeatable_spell_views
    }
}
