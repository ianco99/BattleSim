use std::fmt;

use serde::{Deserialize, Serialize};

use crate::areas::{AreaMoment, AreaMovement, AreaRepeat};
use crate::effects::{Effect, LastingEffect};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LastingArea {
    pub moments: Vec<AreaMoment>,
    pub repeat: AreaRepeat,
    pub is_saving_throw_only_at_first: bool,
    pub effects_while_inside: Vec<LastingEffect>,
    pub effects_per_step_inside: Vec<Effect>,
    pub are_effects_lost_outside: bool,
    pub movement_cost_per_foot: u32,
    pub movement: Option<AreaMovement>,
    pub drift_in_feet: u32,
}

impl LastingArea {
    pub const USUAL_MOVEMENT_COST_PER_FOOT: u32 = 1;
    const DESCRIPTION_SEPARATOR: &'static str = "; ";

    pub fn does_nothing(&self) -> bool {
        self.moments.is_empty()
            && self.effects_while_inside.is_empty()
            && self.effects_per_step_inside.is_empty()
            && self.movement_cost_per_foot == LastingArea::USUAL_MOVEMENT_COST_PER_FOOT
    }

    pub fn is_harmful(&self) -> bool {
        LastingEffect::is_any_harmful(&self.effects_while_inside)
            || Effect::is_any_harmful(&self.effects_per_step_inside)
    }
}

impl fmt::Display for LastingArea {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut descriptions: Vec<String> = vec![String::from("stays there")];
        if !self.moments.is_empty() {
            let mut moments: Vec<String> = Vec::new();
            for moment in &self.moments {
                moments.push(moment.to_string());
            }
            descriptions.push(format!("acts {}", moments.join(", ")));
        }
        if !self.effects_while_inside.is_empty() {
            descriptions.push(format!(
                "inside: {}",
                LastingEffect::describe_all(&self.effects_while_inside)
            ));
        }
        if !self.effects_per_step_inside.is_empty() {
            descriptions.push(format!(
                "every 5 ft walked inside: {}",
                Effect::describe_all(&self.effects_per_step_inside)
            ));
        }
        if self.movement_cost_per_foot != LastingArea::USUAL_MOVEMENT_COST_PER_FOOT {
            descriptions.push(format!(
                "each foot inside costs {} ft",
                self.movement_cost_per_foot
            ));
        }
        formatter.write_str(&descriptions.join(LastingArea::DESCRIPTION_SEPARATOR))
    }
}

impl Default for LastingArea {
    fn default() -> LastingArea {
        LastingArea {
            moments: Vec::new(),
            repeat: AreaRepeat::default(),
            is_saving_throw_only_at_first: false,
            effects_while_inside: Vec::new(),
            effects_per_step_inside: Vec::new(),
            are_effects_lost_outside: false,
            movement_cost_per_foot: LastingArea::USUAL_MOVEMENT_COST_PER_FOOT,
            movement: None,
            drift_in_feet: 0,
        }
    }
}
