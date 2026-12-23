use serde::{Deserialize, Serialize};

use crate::actions::{ActionTargeting, CastingTime, ReactionTrigger};
use crate::areas::LastingArea;
use crate::combatants::{Ability, AbilityCheck, SavingThrow};
use crate::dice::DiceExpression;
use crate::effects::{
    Effect, EffectDuration, EffectEndTrigger, EffectRequirement, LastingEffect, LastingEffectGroup,
};
use crate::spells::{SpellRange, SpellRepeat, SpellResolution, SpellScaling};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spell {
    pub id: String,
    pub name: String,
    pub level: u32,
    pub casting_time: CastingTime,
    pub reaction_triggers: Vec<ReactionTrigger>,
    pub is_verbal: bool,
    pub range: SpellRange,
    pub targeting: ActionTargeting,
    pub resolution: SpellResolution,
    pub effects: Vec<Effect>,
    pub lasting_effects: Vec<LastingEffect>,
    #[serde(default)]
    pub lasting_requirements: Vec<EffectRequirement>,
    #[serde(default)]
    pub lasting_effects_after_failing_again: Vec<LastingEffect>,
    pub later_saving_throw: Option<Ability>,
    pub duration: EffectDuration,
    pub end_triggers: Vec<EffectEndTrigger>,
    pub escape_ability: Option<Ability>,
    pub lasting_area: Option<LastingArea>,
    pub repeat: Option<SpellRepeat>,
    pub is_spellcasting_modifier_added: bool,
    pub scaling: SpellScaling,
    pub outlasts_its_targets: bool,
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
            || match &self.lasting_area {
                Some(lasting_area) => lasting_area.is_harmful(),
                None => false,
            }
    }

    pub fn is_reaction_judged_by_hand(&self) -> bool {
        self.reaction_triggers
            .contains(&ReactionTrigger::JudgedByHand)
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
        Effect::strengthened(
            &self.effects,
            self.additional_dice_when_cast(casting_level, caster_level),
            self.additional_amount_when_cast(casting_level, caster_level, spellcasting_modifier),
        )
    }

    fn additional_dice_when_cast(&self, casting_level: u32, caster_level: u32) -> u32 {
        self.scaling.additional_dice * self.upgrade_count(casting_level, caster_level)
    }

    fn additional_amount_when_cast(
        &self,
        casting_level: u32,
        caster_level: u32,
        spellcasting_modifier: i64,
    ) -> i64 {
        let additional_amount: i64 = i64::from(
            self.scaling.additional_amount * self.upgrade_count(casting_level, caster_level),
        );
        if self.is_spellcasting_modifier_added {
            return additional_amount + spellcasting_modifier;
        }
        additional_amount
    }

    pub fn lasting_part_when_cast(
        &self,
        casting_level: u32,
        caster_level: u32,
        spellcasting_modifier: i64,
        difficulty_class: u32,
    ) -> Option<LastingEffectGroup> {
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
            _ => self.later_saving_throw.map(|ability: Ability| SavingThrow {
                ability,
                difficulty_class,
            }),
        };
        Some(LastingEffectGroup {
            effect_id: self.id.clone(),
            duration: self.duration,
            effects: LastingEffect::strengthened(
                &self.lasting_effects,
                self.additional_dice_when_cast(casting_level, caster_level),
                self.additional_amount_when_cast(
                    casting_level,
                    caster_level,
                    spellcasting_modifier,
                ),
            ),
            repeated_saving_throw,
            effects_of_failing_again: self.effects_of_failing_again(),
            escape_check: self.escape_ability.map(|ability: Ability| AbilityCheck {
                ability,
                difficulty_class,
                skill: None,
            }),
            end_triggers: self.end_triggers.clone(),
        })
    }

    pub fn start_of_lasting_part(&self, lasting_effect_group: LastingEffectGroup) -> Effect {
        let mut effect: Effect = Effect::StartLastingEffects {
            lasting_effect_group,
        };
        for requirement in &self.lasting_requirements {
            effect = Effect::OnlyIf {
                requirement: requirement.clone(),
                effects: vec![effect],
            };
        }
        effect
    }

    pub fn pool_when_cast(
        &self,
        dice: DiceExpression,
        casting_level: u32,
        caster_level: u32,
    ) -> DiceExpression {
        dice.strengthened(
            self.additional_dice_when_cast(casting_level, caster_level),
            0,
        )
    }

    fn effects_of_failing_again(&self) -> Vec<Effect> {
        if self.lasting_effects_after_failing_again.is_empty() {
            return Vec::new();
        }
        vec![Effect::StartLastingEffects {
            lasting_effect_group: LastingEffectGroup {
                effect_id: self.id.clone(),
                duration: self.duration,
                effects: self.lasting_effects_after_failing_again.clone(),
                repeated_saving_throw: None,
                effects_of_failing_again: Vec::new(),
                escape_check: None,
                end_triggers: self.end_triggers.clone(),
            },
        }]
    }

    fn upgrade_count(&self, casting_level: u32, caster_level: u32) -> u32 {
        if !self.is_cantrip() {
            return self
                .scaling
                .upgrades_from(casting_level.saturating_sub(self.level));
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
