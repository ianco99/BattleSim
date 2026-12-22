use crate::combatants::CombatantID;
use crate::conditions::{Condition, Exhaustion};
use crate::rulesets::Ruleset;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveConditions {
    conditions: Vec<Condition>,
    exhaustion: Exhaustion,
}

impl ActiveConditions {
    pub(crate) fn none() -> ActiveConditions {
        ActiveConditions {
            conditions: Vec::new(),
            exhaustion: Exhaustion::new(0),
        }
    }

    pub fn all(&self) -> &[Condition] {
        &self.conditions
    }

    pub fn exhaustion(&self) -> Exhaustion {
        self.exhaustion
    }

    pub fn has(&self, condition: Condition) -> bool {
        self.conditions.contains(&condition)
    }

    pub fn is_incapacitated(&self) -> bool {
        for condition in &self.conditions {
            if condition.is_incapacitating() {
                return true;
            }
        }
        false
    }

    pub fn is_unable_to_move(&self, ruleset: &dyn Ruleset) -> bool {
        for condition in &self.conditions {
            if condition.stops_movement(ruleset) {
                return true;
            }
        }
        false
    }

    pub fn is_immune_to(&self, condition: Condition) -> bool {
        condition == Condition::Poisoned && self.has(Condition::Petrified)
    }

    pub fn has_damage_resistance(&self) -> bool {
        self.has(Condition::Petrified)
    }

    pub fn is_charmed_by(&self, charmer_id: CombatantID) -> bool {
        self.has(Condition::Charmed { charmer_id })
    }

    pub fn is_easier_to_hit(&self, distance_in_feet: u32) -> bool {
        for condition in &self.conditions {
            if condition.gives_attackers_advantage(distance_in_feet) {
                return true;
            }
        }
        false
    }

    pub fn is_harder_to_hit(&self, distance_in_feet: u32) -> bool {
        for condition in &self.conditions {
            if condition.gives_attackers_disadvantage(distance_in_feet) {
                return true;
            }
        }
        false
    }

    pub fn is_hindered_attacking(&self, target_id: CombatantID, ruleset: &dyn Ruleset) -> bool {
        for condition in &self.conditions {
            if condition.hinders_attack_on(target_id, ruleset) {
                return true;
            }
        }
        ruleset.has_exhaustion_disadvantage_on_attacks_and_saving_throws(self.exhaustion)
    }

    pub fn is_hindered_in_ability_checks(&self, ruleset: &dyn Ruleset) -> bool {
        for condition in &self.conditions {
            if condition.hinders_ability_checks() {
                return true;
            }
        }
        ruleset.has_exhaustion_disadvantage_on_ability_checks(self.exhaustion)
    }

    pub fn is_critically_hit_from(&self, distance_in_feet: u32) -> bool {
        for condition in &self.conditions {
            if condition.turns_hits_into_critical_hits(distance_in_feet) {
                return true;
            }
        }
        false
    }

    pub(crate) fn add(&mut self, condition: Condition) {
        if !self.has(condition) {
            self.conditions.push(condition);
        }
    }

    pub(crate) fn remove(&mut self, condition: Condition) {
        self.conditions
            .retain(|active_condition: &Condition| *active_condition != condition);
    }

    pub(crate) fn set_exhaustion(&mut self, exhaustion: Exhaustion) {
        self.exhaustion = exhaustion;
    }
}
