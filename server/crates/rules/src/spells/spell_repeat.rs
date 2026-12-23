use serde::{Deserialize, Serialize};

use crate::actions::{ActionAim, ActionCost};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum RepeatTargets {
    #[default]
    Any,
    Same,
    NewOnceFallen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[serde(deny_unknown_fields)]
pub struct SpellRepeat {
    pub cost: ActionCost,
    #[serde(default)]
    pub targets: RepeatTargets,
    #[serde(default)]
    pub is_idle_when_cast: bool,
}

impl SpellRepeat {
    pub fn can_be_cast_idle(&self) -> bool {
        self.targets == RepeatTargets::Any
    }

    pub fn is_cast_idle_with(&self, aim: &ActionAim) -> bool {
        self.is_idle_when_cast || (self.can_be_cast_idle() && *aim == ActionAim::Oneself)
    }
}
