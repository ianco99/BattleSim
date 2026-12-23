use serde::{Deserialize, Serialize};

use crate::combatants::SavingThrow;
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
    pub end_triggers: Vec<EffectEndTrigger>,
}
