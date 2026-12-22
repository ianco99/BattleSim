use crate::combatants::{CombatantID, SavingThrow};
use crate::conditions::Condition;
use crate::spells::{LastingEffect, LastingSpell, SpellEndTrigger, SpellEnding, SpellSource};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveSpell {
    source: SpellSource,
    spell_id: String,
    effects: Vec<LastingEffect>,
    repeated_saving_throw: Option<SavingThrow>,
    end_triggers: Vec<SpellEndTrigger>,
    ending: SpellEnding,
}

impl ActiveSpell {
    pub(crate) fn new(
        caster_id: CombatantID,
        lasting_spell: &LastingSpell,
        effects: Vec<LastingEffect>,
        ending: SpellEnding,
    ) -> ActiveSpell {
        ActiveSpell {
            source: SpellSource {
                caster_id,
                spell_index: lasting_spell.spell_index,
            },
            spell_id: lasting_spell.spell_id.clone(),
            effects,
            repeated_saving_throw: lasting_spell.repeated_saving_throw,
            end_triggers: lasting_spell.end_triggers.clone(),
            ending,
        }
    }

    pub fn source(&self) -> SpellSource {
        self.source
    }

    pub fn spell_id(&self) -> &str {
        &self.spell_id
    }

    pub fn effects(&self) -> &[LastingEffect] {
        &self.effects
    }

    pub fn repeated_saving_throw(&self) -> Option<SavingThrow> {
        self.repeated_saving_throw
    }

    pub fn ending(&self) -> SpellEnding {
        self.ending
    }

    pub fn ends_when(&self, end_trigger: SpellEndTrigger) -> bool {
        self.end_triggers.contains(&end_trigger)
    }

    pub fn imposed_conditions(&self) -> Vec<Condition> {
        let mut imposed_conditions: Vec<Condition> = Vec::new();
        for effect in &self.effects {
            if let LastingEffect::ImposeCondition { condition } = effect {
                imposed_conditions.push(Condition::from_kind(*condition, self.source.caster_id));
            }
        }
        imposed_conditions
    }
}
