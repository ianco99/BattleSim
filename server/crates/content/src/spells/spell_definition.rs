use rules::effects::Effect;
use rules::spells::{
    CastingTime, LastingEffect, ReactionTrigger, Spell, SpellDuration, SpellEndTrigger, SpellRange,
    SpellResolution, SpellScaling, SpellTargeting,
};
use serde::Deserialize;

use crate::spells::{SpellComponents, SpellSchool};
use crate::{ContentEntry, ContentProblem, ManualFeature};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellDefinition {
    pub id: String,
    pub display_name: String,
    pub level: u32,
    pub school: SpellSchool,
    pub casting_time: CastingTime,
    #[serde(default)]
    pub reaction_triggers: Vec<ReactionTrigger>,
    pub components: SpellComponents,
    pub range: SpellRange,
    pub targeting: SpellTargeting,
    pub resolution: SpellResolution,
    #[serde(default)]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub lasting_effects: Vec<LastingEffect>,
    #[serde(default)]
    pub duration: SpellDuration,
    #[serde(default)]
    pub end_triggers: Vec<SpellEndTrigger>,
    #[serde(default)]
    pub is_spellcasting_modifier_added: bool,
    #[serde(default)]
    pub scaling: SpellScaling,
    #[serde(default)]
    pub manual_features: Vec<ManualFeature>,
}

impl SpellDefinition {
    pub fn create_spell(&self) -> Spell {
        Spell {
            id: self.id.clone(),
            name: self.display_name.clone(),
            level: self.level,
            casting_time: self.casting_time,
            reaction_triggers: self.reaction_triggers.clone(),
            is_verbal: self.components.is_verbal,
            range: self.range,
            targeting: self.targeting,
            resolution: self.resolution,
            effects: self.effects.clone(),
            lasting_effects: self.lasting_effects.clone(),
            duration: self.duration,
            end_triggers: self.end_triggers.clone(),
            is_spellcasting_modifier_added: self.is_spellcasting_modifier_added,
            scaling: self.scaling,
        }
    }

    pub fn mentioned_spell_ids(&self) -> Vec<&str> {
        let mut mentioned_spell_ids: Vec<&str> = Vec::new();
        for reaction_trigger in &self.reaction_triggers {
            if let ReactionTrigger::TargetedBySpell { spell_id } = reaction_trigger {
                mentioned_spell_ids.push(spell_id);
            }
        }
        for lasting_effect in &self.lasting_effects {
            if let LastingEffect::ImmunityToSpell { spell_id } = lasting_effect {
                mentioned_spell_ids.push(spell_id);
            }
        }
        mentioned_spell_ids
    }

    fn check_reaction(&self) -> Result<(), ContentProblem> {
        let is_reaction: bool = self.casting_time == CastingTime::Reaction;
        if is_reaction == self.reaction_triggers.is_empty() {
            return Err(ContentProblem::ReactionTriggersDoNotFitCastingTime);
        }
        if is_reaction && self.targeting != SpellTargeting::Caster {
            return Err(ContentProblem::ReactionSpellDoesNotTargetItsCaster);
        }
        Ok(())
    }

    fn check_duration(&self) -> Result<(), ContentProblem> {
        let does_last: bool = match self.duration {
            SpellDuration::Instantaneous => false,
            SpellDuration::UntilEndOfNextTurn => true,
            SpellDuration::Rounds { count: rounds } | SpellDuration::Concentration { rounds } => {
                if rounds == 0 {
                    return Err(ContentProblem::SpellLastsNoRounds);
                }
                true
            }
        };
        if does_last == self.lasting_effects.is_empty() {
            return Err(ContentProblem::SpellDurationDoesNotFitItsEffects);
        }

        let is_saving_throw_repeated: bool = matches!(
            self.resolution,
            SpellResolution::SavingThrow {
                is_repeated_each_turn: true,
                ..
            }
        );
        if !does_last && (is_saving_throw_repeated || !self.end_triggers.is_empty()) {
            return Err(ContentProblem::NothingLeftToEnd);
        }
        Ok(())
    }

    fn check_targeting(&self) -> Result<(), ContentProblem> {
        let is_cast_from_the_caster: bool = self.range == SpellRange::Caster;
        let can_range_fit: bool = match self.targeting {
            SpellTargeting::Caster => is_cast_from_the_caster,
            SpellTargeting::Creatures { count: 0, .. } => {
                return Err(ContentProblem::SpellWithoutTargets);
            }
            SpellTargeting::Creatures { .. } => !is_cast_from_the_caster,
            SpellTargeting::Area { shape } => shape.has_direction() == is_cast_from_the_caster,
        };
        if !can_range_fit {
            return Err(ContentProblem::SpellRangeDoesNotFitItsTargets { range: self.range });
        }
        Ok(())
    }
}

impl ContentEntry for SpellDefinition {
    const FOLDER_NAME: &'static str = "spells";

    fn id(&self) -> &str {
        &self.id
    }

    fn check(&self) -> Result<(), ContentProblem> {
        if self.display_name.trim().is_empty() {
            return Err(ContentProblem::EmptyDisplayName);
        }
        if self.level > Spell::HIGHEST_LEVEL {
            return Err(ContentProblem::SpellLevelTooHigh { level: self.level });
        }
        if self.effects.is_empty() && self.lasting_effects.is_empty() {
            return Err(ContentProblem::SpellWithoutEffects);
        }
        self.check_reaction()?;
        self.check_duration()?;
        self.check_targeting()
    }
}
