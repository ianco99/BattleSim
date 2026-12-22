use rules::actions::ActionCost;
use rules::effects::Effect;
use rules::spells::{Spell, SpellRange, SpellResolution, SpellScaling, SpellTargeting};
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
    pub casting_time: ActionCost,
    pub components: SpellComponents,
    pub range: SpellRange,
    pub targeting: SpellTargeting,
    pub resolution: SpellResolution,
    pub effects: Vec<Effect>,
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
            name: self.display_name.clone(),
            level: self.level,
            casting_time: self.casting_time,
            is_verbal: self.components.is_verbal,
            range: self.range,
            targeting: self.targeting,
            resolution: self.resolution,
            effects: self.effects.clone(),
            is_spellcasting_modifier_added: self.is_spellcasting_modifier_added,
            scaling: self.scaling,
        }
    }

    fn check_targeting(&self) -> Result<(), ContentProblem> {
        let is_cast_from_the_caster: bool = self.range == SpellRange::Caster;
        let can_range_fit: bool = match self.targeting {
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
        if self.effects.is_empty() {
            return Err(ContentProblem::SpellWithoutEffects);
        }
        self.check_targeting()
    }
}
