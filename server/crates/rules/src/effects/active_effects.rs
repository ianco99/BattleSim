use crate::actions::BasicAction;
use crate::attacks::{AttackDefinition, AttackFilter, DamageType};
use crate::combatants::{Ability, CombatantID, CreatureType};
use crate::conditions::ConditionKind;
use crate::effects::{
    ActiveEffect, Effect, EffectEndTrigger, EffectSource, LastingEffect, TurnMoment,
};
use crate::spells::RepeatableSpell;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveEffects {
    active_effects: Vec<ActiveEffect>,
}

impl ActiveEffects {
    pub fn all(&self) -> &[ActiveEffect] {
        &self.active_effects
    }

    pub fn has(&self, source: EffectSource) -> bool {
        for active_effect in &self.active_effects {
            if active_effect.source() == source {
                return true;
            }
        }
        false
    }

    pub fn repeatable_spell_from(&self, source: EffectSource) -> Option<&RepeatableSpell> {
        for active_effect in &self.active_effects {
            if active_effect.source() == source {
                return active_effect.repeatable_spell();
            }
        }
        None
    }

    pub fn has_effect(&self, effect_id: &str) -> bool {
        for active_effect in &self.active_effects {
            if active_effect.effect_id() == effect_id {
                return true;
            }
        }
        false
    }

    pub fn effects_that_count(&self) -> Vec<(EffectSource, &LastingEffect)> {
        let mut effects_that_count: Vec<(EffectSource, &LastingEffect)> = Vec::new();
        for (effect_position, active_effect) in self.active_effects.iter().enumerate() {
            if self.is_started_again_after(effect_position, active_effect.effect_id()) {
                continue;
            }
            for effect in active_effect.effects() {
                effects_that_count.push((active_effect.source(), effect));
            }
        }
        effects_that_count
    }

    pub fn armor_class_bonus(&self) -> u32 {
        let mut armor_class_bonus: u32 = 0;
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::ArmorClassBonus { amount } = effect {
                armor_class_bonus += amount;
            }
        }
        armor_class_bonus
    }

    pub fn has_any(&self, is_wanted: fn(&LastingEffect) -> bool) -> bool {
        for (_, effect) in self.effects_that_count() {
            if is_wanted(effect) {
                return true;
            }
        }
        false
    }

    pub fn base_armor_class_without_armor(&self) -> Option<u32> {
        let mut base_armor_class: Option<u32> = None;
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::BaseArmorClassWithoutArmor { amount } = effect {
                base_armor_class = base_armor_class.max(Some(*amount));
            }
        }
        base_armor_class
    }

    pub fn minimum_armor_class(&self) -> u32 {
        let mut minimum_armor_class: u32 = 0;
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::MinimumArmorClass { amount } = effect {
                minimum_armor_class = minimum_armor_class.max(*amount);
            }
        }
        minimum_armor_class
    }

    pub fn is_giving_disadvantage_to(&self, attacker_type: CreatureType) -> bool {
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::AttackersOfTypesHaveDisadvantage { creature_types } = effect
                && creature_types.contains(&attacker_type)
            {
                return true;
            }
        }
        false
    }

    pub fn has_bonus_action_option(&self, wanted_basic_action: BasicAction) -> bool {
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::BonusActionOption { basic_action } = effect
                && *basic_action == wanted_basic_action
            {
                return true;
            }
        }
        false
    }

    pub fn source_of_death_ward(&self) -> Option<EffectSource> {
        for (source, effect) in self.effects_that_count() {
            if *effect == LastingEffect::DeathWard {
                return Some(source);
            }
        }
        None
    }

    pub fn is_giving_advantage_to(&self, attacker_id: CombatantID) -> bool {
        for (source, effect) in self.effects_that_count() {
            if *effect == LastingEffect::SourceHasAdvantage && source.combatant_id == attacker_id {
                return true;
            }
        }
        false
    }

    pub fn has_attack_advantage_with(&self, attack: Option<&AttackDefinition>) -> bool {
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::AttackAdvantage { filter } = effect {
                let is_included: bool = match attack {
                    Some(attack) => filter.includes(attack),
                    None => *filter == AttackFilter::Any,
                };
                if is_included {
                    return true;
                }
            }
        }
        false
    }

    pub fn has_saving_throw_advantage_with(&self, ability: Ability) -> bool {
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::SavingThrowAdvantage { abilities } = effect
                && abilities.contains(&ability)
            {
                return true;
            }
        }
        false
    }

    pub fn has_saving_throw_disadvantage_with(&self, ability: Ability) -> bool {
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::SavingThrowDisadvantage { abilities } = effect
                && abilities.contains(&ability)
            {
                return true;
            }
        }
        false
    }

    pub fn is_resistant_to(&self, damage_type: DamageType) -> bool {
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::DamageResistance { damage_types } = effect
                && damage_types.contains(&damage_type)
            {
                return true;
            }
        }
        false
    }

    pub fn is_immune_to_damage(&self, damage_type: DamageType) -> bool {
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::DamageImmunity { damage_types } = effect
                && damage_types.contains(&damage_type)
            {
                return true;
            }
        }
        false
    }

    pub fn is_immune_to_condition(&self, condition_kind: ConditionKind) -> bool {
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::ConditionImmunity { condition } = effect
                && *condition == condition_kind
            {
                return true;
            }
        }
        false
    }

    pub fn weapon_damage_bonus_with(&self, attack: &AttackDefinition) -> u32 {
        let mut weapon_damage_bonus: u32 = 0;
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::WeaponDamageBonus { amount, filter } = effect
                && filter.includes(attack)
            {
                weapon_damage_bonus += amount;
            }
        }
        weapon_damage_bonus
    }

    pub fn weapon_hit_effects_with(&self, attack: &AttackDefinition) -> Vec<Effect> {
        let mut weapon_hit_effects: Vec<Effect> = Vec::new();
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::WeaponHitEffects { effects, filter } = effect
                && filter.includes(attack)
            {
                weapon_hit_effects.extend_from_slice(effects);
            }
        }
        weapon_hit_effects
    }

    pub fn extra_damage_from(&self, attacker_id: CombatantID) -> Vec<Effect> {
        let mut extra_damage: Vec<Effect> = Vec::new();
        for (source, effect) in self.effects_that_count() {
            if let LastingEffect::ExtraDamageFromSource { dice, damage_type } = effect
                && source.combatant_id == attacker_id
            {
                extra_damage.push(Effect::Damage {
                    dice: *dice,
                    damage_type: *damage_type,
                });
            }
        }
        extra_damage
    }

    pub fn effects_each_turn_at(&self, moment: TurnMoment) -> Vec<(EffectSource, Vec<Effect>)> {
        let mut effects_each_turn: Vec<(EffectSource, Vec<Effect>)> = Vec::new();
        for (source, effect) in self.effects_that_count() {
            if let LastingEffect::EachTurn {
                moment: effect_moment,
                effects,
            } = effect
                && *effect_moment == moment
            {
                effects_each_turn.push((source, effects.clone()));
            }
        }
        effects_each_turn
    }

    pub fn changed_speed_in_feet(&self, speed_in_feet: u32) -> u32 {
        let mut changed_speed_in_feet: u32 = speed_in_feet;
        for (_, effect) in self.effects_that_count() {
            match effect {
                LastingEffect::SpeedBonus { in_feet } => {
                    changed_speed_in_feet = changed_speed_in_feet.saturating_add(*in_feet);
                }
                LastingEffect::SpeedPenalty { in_feet } => {
                    changed_speed_in_feet = changed_speed_in_feet.saturating_sub(*in_feet);
                }
                _ => {}
            }
        }
        for (_, effect) in self.effects_that_count() {
            match effect {
                LastingEffect::SpeedDoubled => {
                    changed_speed_in_feet = changed_speed_in_feet.saturating_mul(2);
                }
                LastingEffect::SpeedHalved => changed_speed_in_feet /= 2,
                _ => {}
            }
        }
        changed_speed_in_feet
    }

    pub fn is_giving_attackers_advantage(&self) -> bool {
        for (_, effect) in self.effects_that_count() {
            if *effect == LastingEffect::AttackersHaveAdvantage {
                return true;
            }
        }
        false
    }

    pub fn is_immune_to_spell(&self, spell_id: &str) -> bool {
        for (_, effect) in self.effects_that_count() {
            if let LastingEffect::ImmunityToSpell {
                spell_id: blocked_spell_id,
            } = effect
                && blocked_spell_id == spell_id
            {
                return true;
            }
        }
        false
    }

    pub fn sources_ending_when(&self, end_trigger: EffectEndTrigger) -> Vec<EffectSource> {
        let mut sources: Vec<EffectSource> = Vec::new();
        for active_effect in &self.active_effects {
            if active_effect.ends_when(end_trigger) {
                sources.push(active_effect.source());
            }
        }
        sources
    }

    pub(crate) fn add(&mut self, active_effect: ActiveEffect) {
        self.remove(active_effect.source());
        self.active_effects.push(active_effect);
    }

    pub(crate) fn remember_targets(&mut self, source: EffectSource, target_ids: &[CombatantID]) {
        for active_effect in &mut self.active_effects {
            if active_effect.source() == source {
                active_effect.remember_targets(target_ids);
            }
        }
    }

    pub(crate) fn remove(&mut self, source: EffectSource) {
        self.active_effects
            .retain(|active_effect: &ActiveEffect| active_effect.source() != source);
    }

    fn is_started_again_after(&self, effect_position: usize, effect_id: &str) -> bool {
        for later_effect in &self.active_effects[effect_position + 1..] {
            if later_effect.effect_id() == effect_id {
                return true;
            }
        }
        false
    }
}
