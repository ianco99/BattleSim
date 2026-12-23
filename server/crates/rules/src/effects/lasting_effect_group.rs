use std::fmt;

use serde::{Deserialize, Serialize};

use crate::combatants::{AbilityCheck, SavingThrow};
use crate::effects::{Effect, EffectDuration, EffectEndTrigger, LastingEffect};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct LastingEffectGroup {
    pub effect_id: String,
    pub duration: EffectDuration,
    pub effects: Vec<LastingEffect>,
    #[serde(default)]
    pub repeated_saving_throw: Option<SavingThrow>,
    #[serde(default)]
    pub effects_of_failing_again: Vec<Effect>,
    #[serde(default)]
    pub escape_check: Option<AbilityCheck>,
    #[serde(default)]
    pub end_triggers: Vec<EffectEndTrigger>,
}

impl fmt::Display for LastingEffectGroup {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} ({})",
            LastingEffect::describe_all(&self.effects),
            self.duration
        )?;
        if self.effects_of_failing_again.is_empty() {
            return Ok(());
        }
        write!(
            formatter,
            ", then {} on another failure",
            Effect::describe_all(&self.effects_of_failing_again)
        )
    }
}
