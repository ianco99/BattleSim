use serde::{Deserialize, Serialize};

use crate::combatants::{Ability, CombatantID};
use crate::conditions::{ActiveCondition, Condition, ConditionKind, Exhaustion};
use crate::effects::EffectSource;
use crate::rulesets::Ruleset;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveConditions {
    active_conditions: Vec<ActiveCondition>,
    exhaustion: Exhaustion,
}

impl ActiveConditions {
    pub(crate) fn none() -> ActiveConditions {
        ActiveConditions {
            active_conditions: Vec::new(),
            exhaustion: Exhaustion::new(0),
        }
    }

    pub fn all(&self) -> &[ActiveCondition] {
        &self.active_conditions
    }

    pub fn exhaustion(&self) -> Exhaustion {
        self.exhaustion
    }

    pub fn has(&self, condition: Condition) -> bool {
        self.find_apart_from_effects(condition).is_some()
            || !self.effect_sources_of(condition).is_empty()
    }

    pub fn has_kind(&self, condition_kind: ConditionKind) -> bool {
        for active_condition in &self.active_conditions {
            if active_condition.condition().kind() == condition_kind {
                return true;
            }
        }
        false
    }

    pub fn has_apart_from_effects(&self, condition: Condition) -> bool {
        self.find_apart_from_effects(condition).is_some()
    }

    pub fn find_apart_from_effects(&self, condition: Condition) -> Option<&ActiveCondition> {
        self.active_conditions
            .iter()
            .find(|active_condition: &&ActiveCondition| {
                active_condition.condition() == condition
                    && active_condition.effect_source().is_none()
            })
    }

    pub fn effect_sources_of(&self, condition: Condition) -> Vec<EffectSource> {
        let mut effect_sources: Vec<EffectSource> = Vec::new();
        for active_condition in &self.active_conditions {
            if active_condition.condition() == condition
                && let Some(effect_source) = active_condition.effect_source()
            {
                effect_sources.push(effect_source);
            }
        }
        effect_sources
    }

    pub fn is_incapacitated(&self) -> bool {
        for active_condition in &self.active_conditions {
            if active_condition.condition().is_incapacitating() {
                return true;
            }
        }
        false
    }

    pub fn is_unable_to_move(&self, ruleset: &dyn Ruleset) -> bool {
        for active_condition in &self.active_conditions {
            if active_condition.condition().stops_movement(ruleset) {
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
        for active_condition in &self.active_conditions {
            if active_condition
                .condition()
                .gives_attackers_advantage(distance_in_feet)
            {
                return true;
            }
        }
        false
    }

    pub fn is_harder_to_hit(&self, distance_in_feet: u32) -> bool {
        for active_condition in &self.active_conditions {
            if active_condition
                .condition()
                .gives_attackers_disadvantage(distance_in_feet)
            {
                return true;
            }
        }
        false
    }

    pub fn is_hindered_attacking(&self, target_id: CombatantID, ruleset: &dyn Ruleset) -> bool {
        for active_condition in &self.active_conditions {
            if active_condition
                .condition()
                .hinders_attack_on(target_id, ruleset)
            {
                return true;
            }
        }
        ruleset.has_exhaustion_disadvantage_on_attacks_and_saving_throws(self.exhaustion)
    }

    pub fn is_hindered_in_ability_checks(&self, ruleset: &dyn Ruleset) -> bool {
        for active_condition in &self.active_conditions {
            if active_condition.condition().hinders_ability_checks() {
                return true;
            }
        }
        ruleset.has_exhaustion_disadvantage_on_ability_checks(self.exhaustion)
    }

    pub fn is_failing_saving_throws_with(&self, ability: Ability) -> bool {
        for active_condition in &self.active_conditions {
            if active_condition
                .condition()
                .fails_saving_throws_with(ability)
            {
                return true;
            }
        }
        false
    }

    pub fn is_hindered_in_saving_throws_with(
        &self,
        ability: Ability,
        ruleset: &dyn Ruleset,
    ) -> bool {
        for active_condition in &self.active_conditions {
            if active_condition
                .condition()
                .hinders_saving_throws_with(ability)
            {
                return true;
            }
        }
        ruleset.has_exhaustion_disadvantage_on_attacks_and_saving_throws(self.exhaustion)
    }

    pub fn is_critically_hit_from(&self, distance_in_feet: u32) -> bool {
        for active_condition in &self.active_conditions {
            if active_condition
                .condition()
                .turns_hits_into_critical_hits(distance_in_feet)
            {
                return true;
            }
        }
        false
    }

    pub(crate) fn add(&mut self, active_condition: ActiveCondition) {
        for existing_condition in &self.active_conditions {
            if existing_condition.condition() == active_condition.condition()
                && existing_condition.effect_source() == active_condition.effect_source()
            {
                return;
            }
        }
        self.active_conditions.push(active_condition);
    }

    pub(crate) fn remove_apart_from_effects(&mut self, condition: Condition) {
        self.active_conditions
            .retain(|active_condition: &ActiveCondition| {
                active_condition.condition() != condition
                    || active_condition.effect_source().is_some()
            });
    }

    pub(crate) fn remove_imposed_by(&mut self, effect_source: EffectSource) {
        self.active_conditions
            .retain(|active_condition: &ActiveCondition| {
                active_condition.effect_source() != Some(effect_source)
            });
    }

    pub(crate) fn set_binding_hit_points(&mut self, condition: Condition, hit_points: u32) {
        for active_condition in &mut self.active_conditions {
            if active_condition.condition() == condition {
                active_condition.set_binding_hit_points(hit_points);
            }
        }
    }

    pub(crate) fn set_exhaustion(&mut self, exhaustion: Exhaustion) {
        self.exhaustion = exhaustion;
    }
}
