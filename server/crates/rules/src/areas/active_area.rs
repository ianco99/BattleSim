use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::areas::{AreaID, AreaMoment, AreaPlacement, AreaRepeat, LastingArea};
use crate::battlefields::{AreaShape, Battlefield, OccupiedSpace};
use crate::combatants::{Combatant, CombatantID, LifeState, SavingThrow, SideID};
use crate::effects::{Effect, EffectEnding, EffectSource};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveArea {
    pub(crate) id: AreaID,
    pub(crate) source: EffectSource,
    pub(crate) effect_id: String,
    pub(crate) shape: AreaShape,
    pub(crate) placement: AreaPlacement,
    pub(crate) spared_side_id: Option<SideID>,
    pub(crate) lasting_area: LastingArea,
    pub(crate) effects: Vec<Effect>,
    pub(crate) saving_throw: Option<SavingThrow>,
    pub(crate) is_damage_halved_on_success: bool,
    pub(crate) ending: EffectEnding,
    pub(crate) occupant_ids: BTreeSet<CombatantID>,
    pub(crate) affected_this_turn_ids: BTreeSet<CombatantID>,
    pub(crate) has_moved_this_turn: bool,
}

impl ActiveArea {
    pub fn id(&self) -> AreaID {
        self.id
    }

    pub fn source(&self) -> EffectSource {
        self.source
    }

    pub fn shape(&self) -> AreaShape {
        self.shape
    }

    pub fn placement(&self) -> AreaPlacement {
        self.placement
    }

    pub fn is_harmful(&self) -> bool {
        Effect::is_any_harmful(&self.effects) || self.lasting_area.is_harmful()
    }

    pub fn lasting_area(&self) -> &LastingArea {
        &self.lasting_area
    }

    pub fn ending(&self) -> EffectEnding {
        self.ending
    }

    pub fn occupant_ids(&self) -> &BTreeSet<CombatantID> {
        &self.occupant_ids
    }

    pub fn has_occupant(&self, combatant_id: CombatantID) -> bool {
        self.occupant_ids.contains(&combatant_id)
    }

    pub fn has_moved_this_turn(&self) -> bool {
        self.has_moved_this_turn
    }

    pub fn acts_when(&self, moment: AreaMoment) -> bool {
        self.lasting_area.moments.contains(&moment)
    }

    pub fn is_done_with(&self, combatant_id: CombatantID) -> bool {
        self.affected_this_turn_ids.contains(&combatant_id)
    }

    pub fn is_covering(
        &self,
        combatant: &Combatant,
        space: OccupiedSpace,
        battlefield: &dyn Battlefield,
    ) -> bool {
        self.can_affect(combatant) && self.placement.is_covering(self.shape, space, battlefield)
    }

    pub fn effects_against(&self, target: &Combatant) -> Vec<Effect> {
        let is_under_effect: bool = target.active_effects().has(self.source);
        let does_save: bool = match (is_under_effect, self.lasting_area.repeat) {
            (true, AreaRepeat::IsSpared) => return Vec::new(),
            (true, AreaRepeat::FailsWithoutSaving) => false,
            _ => !self.lasting_area.is_saving_throw_only_at_first,
        };
        match self.saving_throw {
            Some(saving_throw) if does_save => vec![Effect::RequireSavingThrow {
                saving_throw,
                failure_effects: self.effects.clone(),
                is_damage_halved_on_success: self.is_damage_halved_on_success,
            }],
            _ => self.effects.clone(),
        }
    }

    pub fn does_lose_effects_outside(&self) -> bool {
        self.lasting_area.are_effects_lost_outside
            || !self.lasting_area.effects_while_inside.is_empty()
    }

    pub fn can_affect(&self, combatant: &Combatant) -> bool {
        let is_own_user: bool =
            self.shape.starts_at_its_user() && combatant.id() == self.source.combatant_id;
        combatant.life_state() != LifeState::Dead
            && !is_own_user
            && self.spared_side_id != Some(combatant.side_id())
    }
}
