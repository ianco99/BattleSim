use rules::actions::{ActionTargeting, CastingTime, ReactionTrigger};
use rules::areas::LastingArea;
use rules::combatants::Ability;
use rules::effects::{Effect, EffectDuration, EffectEndTrigger, EffectRequirement, LastingEffect};
use rules::spells::{Spell, SpellRange, SpellRepeat, SpellResolution, SpellScaling};
use serde::Deserialize;

use crate::spells::{SpellComponents, SpellSchool};
use crate::{ContentEntry, ContentProblem, ManualFeature};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellDefinition {
    pub id: String,
    pub display_name: String,
    pub level: u32,
    #[serde(default)]
    pub class_ids: Vec<String>,
    pub school: SpellSchool,
    pub casting_time: CastingTime,
    #[serde(default)]
    pub reaction_triggers: Vec<ReactionTrigger>,
    pub components: SpellComponents,
    pub range: SpellRange,
    pub targeting: ActionTargeting,
    pub resolution: SpellResolution,
    #[serde(default)]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub lasting_effects: Vec<LastingEffect>,
    #[serde(default)]
    pub lasting_requirements: Vec<EffectRequirement>,
    #[serde(default)]
    pub lasting_effects_after_failing_again: Vec<LastingEffect>,
    #[serde(default)]
    pub later_saving_throw: Option<Ability>,
    #[serde(default)]
    pub duration: EffectDuration,
    #[serde(default)]
    pub end_triggers: Vec<EffectEndTrigger>,
    #[serde(default)]
    pub escape_ability: Option<Ability>,
    #[serde(default)]
    pub lasting_area: Option<LastingArea>,
    #[serde(default)]
    pub repeat: Option<SpellRepeat>,
    #[serde(default)]
    pub is_spellcasting_modifier_added: bool,
    #[serde(default)]
    pub scaling: SpellScaling,
    #[serde(default)]
    pub outlasts_its_targets: bool,
    #[serde(default)]
    pub manual_features: Vec<ManualFeature>,
    #[serde(default)]
    pub description: String,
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
            lasting_requirements: self.lasting_requirements.clone(),
            lasting_effects_after_failing_again: self.lasting_effects_after_failing_again.clone(),
            later_saving_throw: self.later_saving_throw,
            duration: self.duration,
            end_triggers: self.end_triggers.clone(),
            escape_ability: self.escape_ability,
            lasting_area: self.lasting_area.clone(),
            repeat: self.repeat,
            is_spellcasting_modifier_added: self.is_spellcasting_modifier_added,
            scaling: self.scaling,
            outlasts_its_targets: self.outlasts_its_targets,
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

    pub fn does_nothing(&self) -> bool {
        self.effects.is_empty()
            && self.lasting_effects.is_empty()
            && self.lasting_area.is_none()
            && self.targeting != ActionTargeting::Space
    }

    fn check_later_saving_throws(&self) -> Result<(), ContentProblem> {
        let is_saving_throw_repeated: bool = self.later_saving_throw.is_some()
            || matches!(
                self.resolution,
                SpellResolution::SavingThrow {
                    is_repeated_each_turn: true,
                    ..
                }
            );
        let is_later_part_lost: bool =
            !self.lasting_effects_after_failing_again.is_empty() && !is_saving_throw_repeated;
        let is_lasting_part_missing: bool = self.lasting_effects.is_empty()
            && (is_saving_throw_repeated || !self.lasting_requirements.is_empty());
        if is_later_part_lost || is_lasting_part_missing {
            return Err(ContentProblem::LaterSavingThrowsDoNotFitTheSpell);
        }
        Ok(())
    }

    fn check_reaction(&self) -> Result<(), ContentProblem> {
        let is_reaction: bool = self.casting_time == CastingTime::Reaction;
        if is_reaction == self.reaction_triggers.is_empty() {
            return Err(ContentProblem::ReactionTriggersDoNotFitCastingTime);
        }
        let is_judged_by_hand: bool = self
            .reaction_triggers
            .contains(&ReactionTrigger::JudgedByHand);
        if is_reaction && !is_judged_by_hand && self.targeting != ActionTargeting::Oneself {
            return Err(ContentProblem::ReactionSpellDoesNotTargetItsCaster);
        }
        Ok(())
    }

    fn check_duration(&self) -> Result<(), ContentProblem> {
        let does_last: bool = match self.duration {
            EffectDuration::Instantaneous => false,
            EffectDuration::UntilEndOfNextTurn => true,
            EffectDuration::Rounds { count: rounds } | EffectDuration::Concentration { rounds } => {
                if rounds == 0 {
                    return Err(ContentProblem::SpellLastsNoRounds);
                }
                true
            }
        };
        let is_nothing_lasting: bool =
            self.lasting_effects.is_empty() && self.lasting_area.is_none();
        if does_last == is_nothing_lasting && !self.outlasts_its_targets && self.repeat.is_none() {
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
        if self.scaling.slot_levels_per_upgrade == 0 {
            return Err(ContentProblem::SpellNeverUpgrades);
        }
        Ok(())
    }

    fn check_repeat(&self) -> Result<(), ContentProblem> {
        if self.repeat.is_none() {
            return Ok(());
        }
        let can_be_repeated: bool = self.duration != EffectDuration::Instantaneous
            && self.lasting_area.is_none()
            && self.targeting != ActionTargeting::Oneself
            && !self.does_nothing()
            && !self.outlasts_its_targets;
        if !can_be_repeated {
            return Err(ContentProblem::RepeatDoesNotFitItsSpell);
        }
        Ok(())
    }

    fn check_lasting_area(&self) -> Result<(), ContentProblem> {
        let lasting_area: &LastingArea = match &self.lasting_area {
            Some(lasting_area) => lasting_area,
            None => return Ok(()),
        };
        if !matches!(self.targeting, ActionTargeting::Area { .. }) {
            return Err(ContentProblem::LastingAreaWithoutArea);
        }
        if lasting_area.does_nothing() {
            return Err(ContentProblem::LastingAreaDoesNothing);
        }
        if matches!(self.resolution, SpellResolution::AttackRoll { .. })
            || (!self.lasting_effects.is_empty() && !lasting_area.effects_while_inside.is_empty())
            || lasting_area.movement_cost_per_foot < LastingArea::USUAL_MOVEMENT_COST_PER_FOOT
        {
            return Err(ContentProblem::LastingAreaDoesNotFitItsSpell);
        }
        Ok(())
    }

    fn check_targeting(&self) -> Result<(), ContentProblem> {
        let is_cast_from_the_caster: bool = self.range == SpellRange::Caster;
        let can_range_fit: bool = match self.targeting {
            ActionTargeting::Oneself => is_cast_from_the_caster || self.does_nothing(),
            ActionTargeting::Creatures { count: 0, .. } => {
                return Err(ContentProblem::SpellWithoutTargets);
            }
            ActionTargeting::Creatures { .. } => !is_cast_from_the_caster,
            ActionTargeting::Space => {
                !is_cast_from_the_caster && self.resolution == SpellResolution::Automatic
            }
            ActionTargeting::Area { shape, .. } => {
                shape.starts_at_its_user() == is_cast_from_the_caster
            }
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
        if self.does_nothing() && self.manual_features.is_empty() {
            return Err(ContentProblem::SpellWithoutEffects);
        }
        if Effect::is_any_already_rolled(&self.effects) {
            return Err(ContentProblem::DamageAlreadyRolled);
        }
        self.check_reaction()?;
        self.check_duration()?;
        self.check_lasting_area()?;
        self.check_repeat()?;
        self.check_later_saving_throws()?;
        self.check_targeting()
    }
}
