use crate::combatants::SavingThrow;
use crate::effects::Effect;
use crate::spells::{
    CastingTime, LastingEffect, LastingSpell, ReactionTrigger, SpellDuration, SpellEndTrigger,
    SpellRange, SpellResolution, SpellScaling, SpellTargeting,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spell {
    pub id: String,
    pub name: String,
    pub level: u32,
    pub casting_time: CastingTime,
    pub reaction_triggers: Vec<ReactionTrigger>,
    pub is_verbal: bool,
    pub range: SpellRange,
    pub targeting: SpellTargeting,
    pub resolution: SpellResolution,
    pub effects: Vec<Effect>,
    pub lasting_effects: Vec<LastingEffect>,
    pub duration: SpellDuration,
    pub end_triggers: Vec<SpellEndTrigger>,
    pub is_spellcasting_modifier_added: bool,
    pub scaling: SpellScaling,
}

impl Spell {
    pub const CANTRIP_LEVEL: u32 = 0;
    pub const HIGHEST_LEVEL: u32 = 9;
    const CASTER_LEVELS_THAT_UPGRADE_CANTRIPS: [u32; 3] = [5, 11, 17];

    pub fn is_cantrip(&self) -> bool {
        self.level == Spell::CANTRIP_LEVEL
    }

    pub fn is_harmful(&self) -> bool {
        Effect::is_any_harmful(&self.effects)
            || LastingEffect::is_any_harmful(&self.lasting_effects)
    }

    pub fn can_be_cast_at(&self, casting_level: u32) -> bool {
        if self.is_cantrip() {
            return casting_level == Spell::CANTRIP_LEVEL;
        }
        (self.level..=Spell::HIGHEST_LEVEL).contains(&casting_level)
    }

    pub fn target_count_when_cast(
        &self,
        base_count: u32,
        casting_level: u32,
        caster_level: u32,
    ) -> u32 {
        base_count
            + self.scaling.additional_targets * self.upgrade_count(casting_level, caster_level)
    }

    pub fn effects_when_cast(
        &self,
        casting_level: u32,
        caster_level: u32,
        spellcasting_modifier: i64,
    ) -> Vec<Effect> {
        let additional_dice: u32 =
            self.scaling.additional_dice * self.upgrade_count(casting_level, caster_level);
        let additional_amount: i64 = if self.is_spellcasting_modifier_added {
            spellcasting_modifier
        } else {
            0
        };
        Effect::strengthened(&self.effects, additional_dice, additional_amount)
    }

    pub fn lasting_part(&self, spell_index: usize, difficulty_class: u32) -> Option<LastingSpell> {
        if self.lasting_effects.is_empty() {
            return None;
        }

        let repeated_saving_throw: Option<SavingThrow> = match self.resolution {
            SpellResolution::SavingThrow {
                ability,
                is_repeated_each_turn: true,
                ..
            } => Some(SavingThrow {
                ability,
                difficulty_class,
            }),
            _ => None,
        };
        Some(LastingSpell {
            spell_index,
            spell_id: self.id.clone(),
            duration: self.duration,
            effects: self.lasting_effects.clone(),
            repeated_saving_throw,
            end_triggers: self.end_triggers.clone(),
        })
    }

    fn upgrade_count(&self, casting_level: u32, caster_level: u32) -> u32 {
        if !self.is_cantrip() {
            return casting_level.saturating_sub(self.level);
        }

        let mut upgrade_count: u32 = 0;
        for upgrade_level in Spell::CASTER_LEVELS_THAT_UPGRADE_CANTRIPS {
            if caster_level >= upgrade_level {
                upgrade_count += 1;
            }
        }
        upgrade_count
    }
}
