use crate::combatants::{Ability, CombatantID};
use crate::conditions::{ActiveCondition, Condition, Exhaustion};
use crate::rulesets::Ruleset;
use crate::spells::SpellSource;

#[derive(Clone, Debug, PartialEq, Eq)]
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
        self.find_apart_from_spells(condition).is_some()
            || !self.spell_sources_of(condition).is_empty()
    }

    pub fn has_apart_from_spells(&self, condition: Condition) -> bool {
        self.find_apart_from_spells(condition).is_some()
    }

    pub fn find_apart_from_spells(&self, condition: Condition) -> Option<&ActiveCondition> {
        self.active_conditions
            .iter()
            .find(|active_condition: &&ActiveCondition| {
                active_condition.condition() == condition
                    && active_condition.spell_source().is_none()
            })
    }

    pub fn spell_sources_of(&self, condition: Condition) -> Vec<SpellSource> {
        let mut spell_sources: Vec<SpellSource> = Vec::new();
        for active_condition in &self.active_conditions {
            if active_condition.condition() == condition
                && let Some(spell_source) = active_condition.spell_source()
            {
                spell_sources.push(spell_source);
            }
        }
        spell_sources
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
                && existing_condition.spell_source() == active_condition.spell_source()
            {
                return;
            }
        }
        self.active_conditions.push(active_condition);
    }

    pub(crate) fn remove_apart_from_spells(&mut self, condition: Condition) {
        self.active_conditions
            .retain(|active_condition: &ActiveCondition| {
                active_condition.condition() != condition
                    || active_condition.spell_source().is_some()
            });
    }

    pub(crate) fn remove_imposed_by(&mut self, spell_source: SpellSource) {
        self.active_conditions
            .retain(|active_condition: &ActiveCondition| {
                active_condition.spell_source() != Some(spell_source)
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
