use crate::spells::{ActiveSpell, LastingEffect, SpellEndTrigger, SpellSource};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveSpells {
    active_spells: Vec<ActiveSpell>,
}

impl ActiveSpells {
    pub fn all(&self) -> &[ActiveSpell] {
        &self.active_spells
    }

    pub fn has(&self, source: SpellSource) -> bool {
        for active_spell in &self.active_spells {
            if active_spell.source() == source {
                return true;
            }
        }
        false
    }

    pub fn has_spell(&self, spell_id: &str) -> bool {
        for active_spell in &self.active_spells {
            if active_spell.spell_id() == spell_id {
                return true;
            }
        }
        false
    }

    pub fn effects_that_count(&self) -> Vec<(SpellSource, &LastingEffect)> {
        let mut effects_that_count: Vec<(SpellSource, &LastingEffect)> = Vec::new();
        for (spell_position, active_spell) in self.active_spells.iter().enumerate() {
            if self.is_cast_again_after(spell_position, active_spell.spell_id()) {
                continue;
            }
            for effect in active_spell.effects() {
                effects_that_count.push((active_spell.source(), effect));
            }
        }
        effects_that_count
    }

    pub fn armor_class_bonus(&self) -> u32 {
        let mut armor_class_bonus: u32 = 0;
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::ArmorClassBonus { amount } = effect {
                armor_class_bonus += amount;
            }
        }
        armor_class_bonus
    }

    pub fn is_giving_attackers_advantage(&self) -> bool {
        for (_, effect) in self.effects_that_count() {
            if *effect == LastingEffect::AttackersHaveAdvantage {
                return true;
            }
        }
        false
    }

    pub fn is_immune_to_spell(&self, spell_id: &str) -> bool {
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::ImmunityToSpell {
                spell_id: blocked_spell_id,
            } = effect
                && blocked_spell_id == spell_id
            {
                return true;
            }
        }
        false
    }

    pub fn sources_ending_when(&self, end_trigger: SpellEndTrigger) -> Vec<SpellSource> {
        let mut sources: Vec<SpellSource> = Vec::new();
        for active_spell in &self.active_spells {
            if active_spell.ends_when(end_trigger) {
                sources.push(active_spell.source());
            }
        }
        sources
    }

    pub(crate) fn add(&mut self, active_spell: ActiveSpell) {
        self.remove(active_spell.source());
        self.active_spells.push(active_spell);
    }

    pub(crate) fn remove(&mut self, source: SpellSource) {
        self.active_spells
            .retain(|active_spell: &ActiveSpell| active_spell.source() != source);
    }

    fn is_cast_again_after(&self, spell_position: usize, spell_id: &str) -> bool {
        for later_spell in &self.active_spells[spell_position + 1..] {
            if later_spell.spell_id() == spell_id {
                return true;
            }
        }
        false
    }
}
