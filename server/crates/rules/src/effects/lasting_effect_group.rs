use serde::{Deserialize, Serialize};

use crate::combatants::SavingThrow;
use crate::effects::{EffectDuration, EffectEndTrigger, LastingEffect};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LastingEffectGroup {
    pub effect_id: String,
    pub duration: EffectDuration,
    pub effects: Vec<LastingEffect>,
    #[serde(default)]
    pub repeated_saving_throw: Option<SavingThrow>,
    #[serde(default)]
    pub end_triggers: Vec<EffectEndTrigger>,
}
