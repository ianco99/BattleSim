use crate::actions::ActionCost;
use crate::effects::Effect;
use crate::spells::{SpellRange, SpellResolution, SpellScaling, SpellTargeting};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spell {
    pub name: String,
    pub level: u32,
    pub casting_time: ActionCost,
    pub is_verbal: bool,
    pub range: SpellRange,
    pub targeting: SpellTargeting,
    pub resolution: SpellResolution,
    pub effects: Vec<Effect>,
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
