use serde::{Deserialize, Serialize};

use crate::actions::{ActionTargeting, Recharge, ResourceCost, SpecialActionCost};
use crate::effects::{Effect, EffectDuration, EffectEndTrigger, LastingEffect, LastingEffectGroup};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct SpecialActionDefinition {
    pub name: String,
    #[serde(default)]
    pub cost: SpecialActionCost,
    #[serde(default)]
    pub targeting: ActionTargeting,
    #[serde(default)]
    pub range_in_feet: u32,
    #[serde(default)]
    pub recharge: Option<Recharge>,
    #[serde(default)]
    pub resource_cost: Option<ResourceCost>,
    #[serde(default)]
    pub spell_slot_level: Option<u32>,
    #[serde(default)]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub lasting_effects: Vec<LastingEffect>,
    #[serde(default)]
    pub duration: EffectDuration,
    #[serde(default)]
    pub end_triggers: Vec<EffectEndTrigger>,
    #[serde(default)]
    pub manual_effect: Option<String>,
}

impl SpecialActionDefinition {
    pub fn is_harmful(&self) -> bool {
        self.targeting != ActionTargeting::Oneself
            && (Effect::is_any_harmful(&self.effects)
                || LastingEffect::is_any_harmful(&self.lasting_effects))
    }

    pub fn is_legendary(&self) -> bool {
        self.cost == SpecialActionCost::Legendary
    }

    pub fn does_nothing(&self) -> bool {
        self.effects.is_empty()
            && self.lasting_effects.is_empty()
            && self.manual_effect.is_none()
            && self.targeting != ActionTargeting::Space
    }

    pub fn all_effects(&self) -> Vec<Effect> {
        let mut all_effects: Vec<Effect> = self.effects.clone();
        if !self.lasting_effects.is_empty() {
            all_effects.push(Effect::StartLastingEffects {
                lasting_effect_group: LastingEffectGroup {
                    effect_id: self.name.clone(),
                    duration: self.duration,
                    effects: self.lasting_effects.clone(),
                    repeated_saving_throw: None,
                    effects_of_failing_again: Vec::new(),
                    escape_check: None,
                    end_triggers: self.end_triggers.clone(),
                },
            });
        }
        all_effects
    }
}
