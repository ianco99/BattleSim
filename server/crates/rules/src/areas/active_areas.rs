use crate::areas::{ActiveArea, AreaID, AreaPlacement, LastingArea};
use crate::battlefields::{Battlefield, Position};
use crate::combatants::{Combatant, CombatantID};
use crate::effects::EffectSource;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveAreas {
    active_areas: Vec<ActiveArea>,
    next_area_id: u32,
}

impl ActiveAreas {
    pub fn all(&self) -> &[ActiveArea] {
        &self.active_areas
    }

    pub fn is_empty(&self) -> bool {
        self.active_areas.is_empty()
    }

    pub fn next_area_id(&self) -> AreaID {
        AreaID::new(self.next_area_id)
    }

    pub fn find(&self, area_id: AreaID) -> Option<&ActiveArea> {
        self.active_areas
            .iter()
            .find(|active_area: &&ActiveArea| active_area.id == area_id)
    }

    pub fn area_ids(&self) -> Vec<AreaID> {
        let mut area_ids: Vec<AreaID> = Vec::new();
        for active_area in &self.active_areas {
            area_ids.push(active_area.id);
        }
        area_ids
    }

    pub fn area_ids_from(&self, source: EffectSource) -> Vec<AreaID> {
        let mut area_ids: Vec<AreaID> = Vec::new();
        for active_area in &self.active_areas {
            if active_area.source == source {
                area_ids.push(active_area.id);
            }
        }
        area_ids
    }

    pub fn area_ids_of(&self, combatant_id: CombatantID) -> Vec<AreaID> {
        let mut area_ids: Vec<AreaID> = Vec::new();
        for active_area in &self.active_areas {
            if active_area.source.combatant_id == combatant_id {
                area_ids.push(active_area.id);
            }
        }
        area_ids
    }

    pub fn movement_cost_per_foot_at(
        &self,
        position: Position,
        mover: &Combatant,
        battlefield: &dyn Battlefield,
    ) -> u32 {
        let mut movement_cost_per_foot: u32 = LastingArea::USUAL_MOVEMENT_COST_PER_FOOT;
        for active_area in &self.active_areas {
            let area_cost_per_foot: u32 = active_area.lasting_area.movement_cost_per_foot;
            if area_cost_per_foot > movement_cost_per_foot
                && active_area.is_covering(mover, mover.space_at(position), battlefield)
            {
                movement_cost_per_foot = area_cost_per_foot;
            }
        }
        movement_cost_per_foot
    }

    pub(crate) fn add(&mut self, active_area: ActiveArea) {
        self.next_area_id = active_area.id.value() + 1;
        self.active_areas.push(active_area);
    }

    pub(crate) fn remove(&mut self, area_id: AreaID) {
        self.active_areas
            .retain(|active_area: &ActiveArea| active_area.id != area_id);
    }

    pub(crate) fn place(
        &mut self,
        area_id: AreaID,
        placement: AreaPlacement,
        is_moved_by_its_source: bool,
    ) {
        if let Some(active_area) = self.find_mut(area_id) {
            active_area.placement = placement;
            active_area.has_moved_this_turn =
                active_area.has_moved_this_turn || is_moved_by_its_source;
        }
    }

    pub(crate) fn add_occupant(&mut self, area_id: AreaID, combatant_id: CombatantID) {
        if let Some(active_area) = self.find_mut(area_id) {
            active_area.occupant_ids.insert(combatant_id);
        }
    }

    pub(crate) fn remove_occupant(&mut self, area_id: AreaID, combatant_id: CombatantID) {
        if let Some(active_area) = self.find_mut(area_id) {
            active_area.occupant_ids.remove(&combatant_id);
        }
    }

    pub(crate) fn remove_occupant_everywhere(&mut self, combatant_id: CombatantID) {
        for active_area in &mut self.active_areas {
            active_area.occupant_ids.remove(&combatant_id);
        }
    }

    pub(crate) fn mark_affected(&mut self, area_id: AreaID, combatant_id: CombatantID) {
        if let Some(active_area) = self.find_mut(area_id) {
            active_area.affected_this_turn_ids.insert(combatant_id);
        }
    }

    pub(crate) fn start_turn_of(&mut self, combatant_id: CombatantID) {
        for active_area in &mut self.active_areas {
            active_area.affected_this_turn_ids.clear();
            if active_area.source.combatant_id == combatant_id {
                active_area.has_moved_this_turn = false;
            }
        }
    }

    fn find_mut(&mut self, area_id: AreaID) -> Option<&mut ActiveArea> {
        self.active_areas
            .iter_mut()
            .find(|active_area: &&mut ActiveArea| active_area.id == area_id)
    }
}
