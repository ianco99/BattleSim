use rules::attacks::DamageType;
use rules::combatants::{Combatant, LifeState};
use rules::conditions::ConditionKind;
use rules::effects::{Effect, EffectRequirement, LastingEffect, LastingEffectGroup};

use crate::hit_chance::HitChance;
use crate::surroundings::Surroundings;

#[derive(Clone, Copy)]
pub(crate) struct EffectAppraiser<'battle> {
    surroundings: Surroundings<'battle>,
}

impl<'battle> EffectAppraiser<'battle> {
    const HARM_TO_AN_ALLY_FACTOR: i64 = 2;
    const VALUE_OF_SAVING_A_FALLEN_ALLY: i64 = 30;
    const VALUE_OF_A_FINISHING_BLOW: i64 = 12;
    const VALUE_OF_A_BONUS_DIE: i64 = 6;
    const VALUE_OF_A_PENALTY_DIE: i64 = 5;
    const VALUE_OF_AN_ARMOR_CLASS_POINT: i64 = 2;
    const VALUE_OF_A_CRIPPLING_CONDITION: i64 = 25;
    const VALUE_OF_A_MINOR_CONDITION: i64 = 6;
    const VALUE_OF_ADVANTAGE: i64 = 5;
    const VALUE_OF_RESISTANCE: i64 = 6;
    const VALUE_OF_AN_ACTION: i64 = 9;
    const VALUE_OF_AN_ATTACK: i64 = 5;
    const VALUE_OF_ENDING_A_CONDITION: i64 = 10;
    const USUAL_HITS_WITH_A_LASTING_BONUS: i64 = 2;
    const RANGE_THAT_CALLS_FOR_PREPARATION_IN_FEET: u32 = 40;
    const HIT_POINT_DIVISOR_FOR_BADLY_HURT: u32 = 2;

    pub fn new(surroundings: Surroundings<'battle>) -> EffectAppraiser<'battle> {
        EffectAppraiser { surroundings }
    }

    pub fn value_of(&self, effects: &[Effect], target: &Combatant, chance: HitChance) -> i64 {
        let harm: i64 = self.harm_of(effects, target, chance);
        let help: i64 = chance.applied_to(self.help_of(effects, target));
        if self.surroundings.is_enemy(target) {
            return harm - help;
        }
        help - harm * EffectAppraiser::HARM_TO_AN_ALLY_FACTOR
    }

    pub fn average_damage(&self, effects: &[Effect], target: &Combatant) -> i64 {
        let mut average_damage: i64 = 0;
        for effect in effects {
            average_damage += match effect {
                Effect::Damage { dice, damage_type } => {
                    EffectAppraiser::adjusted_damage(dice.average(), *damage_type, target)
                }
                Effect::Die => i64::from(target.hit_points().current()),
                Effect::OnlyIf {
                    requirement: EffectRequirement::TargetHasAtMost { hit_points },
                    effects,
                } => {
                    if target.hit_points().current() <= *hit_points {
                        self.average_damage(effects, target)
                    } else {
                        0
                    }
                }
                Effect::OnlyIf { effects, .. } => self.average_damage(effects, target) / 2,
                Effect::RequireSavingThrow {
                    saving_throw,
                    failure_effects,
                    is_damage_halved_on_success,
                } => {
                    let mut chance: HitChance = HitChance::of_failed_save(
                        target,
                        saving_throw.ability,
                        saving_throw.difficulty_class,
                    );
                    if *is_damage_halved_on_success {
                        chance = chance.counting_half_on_a_miss();
                    }
                    chance.applied_to(self.average_damage(failure_effects, target))
                        / HitChance::CERTAIN.applied_to(1)
                }
                _ => 0,
            };
        }
        average_damage
    }

    fn harm_of(&self, effects: &[Effect], target: &Combatant, chance: HitChance) -> i64 {
        let hit_points: i64 = i64::from(target.hit_points().current());
        let average_damage: i64 = self.average_damage(effects, target);
        let mut points: i64 = average_damage.min(hit_points);
        if average_damage > 0 && average_damage >= hit_points {
            points += EffectAppraiser::VALUE_OF_A_FINISHING_BLOW;
        }
        if hit_points > 0 {
            points += points * points / hit_points / 2;
        }
        points += self.lasting_harm_of(effects, target);
        chance.applied_to(points)
    }

    fn lasting_harm_of(&self, effects: &[Effect], target: &Combatant) -> i64 {
        let mut points: i64 = 0;
        for effect in effects {
            points += match effect {
                Effect::ApplyCondition { condition, .. } => {
                    EffectAppraiser::value_of_condition(*condition, target)
                }
                Effect::RequireSavingThrow {
                    failure_effects, ..
                }
                | Effect::OnlyIf {
                    effects: failure_effects,
                    ..
                } => self.lasting_harm_of(failure_effects, target) / 2,
                Effect::StartLastingEffects {
                    lasting_effect_group,
                } => self.harm_of_group(lasting_effect_group, target),
                _ => 0,
            };
        }
        points
    }

    fn harm_of_group(&self, group: &LastingEffectGroup, target: &Combatant) -> i64 {
        if target.active_effects().has_effect(&group.effect_id) {
            return 0;
        }
        let mut points: i64 = 0;
        for lasting_effect in &group.effects {
            points += match lasting_effect {
                LastingEffect::ImposeCondition { condition } => {
                    EffectAppraiser::value_of_condition(*condition, target)
                }
                LastingEffect::RollPenalty { .. }
                | LastingEffect::AttackDisadvantage
                | LastingEffect::SavingThrowDisadvantage { .. }
                | LastingEffect::NoReactions
                | LastingEffect::SpeedHalved => EffectAppraiser::VALUE_OF_A_PENALTY_DIE,
                LastingEffect::AttackersHaveAdvantage | LastingEffect::SourceHasAdvantage => {
                    EffectAppraiser::VALUE_OF_ADVANTAGE
                }
                LastingEffect::ExtraDamageFromSource { dice, .. } => {
                    dice.average() * EffectAppraiser::USUAL_HITS_WITH_A_LASTING_BONUS
                }
                LastingEffect::EachTurn { effects, .. } => {
                    self.average_damage(effects, target)
                        * EffectAppraiser::USUAL_HITS_WITH_A_LASTING_BONUS
                }
                _ => 0,
            };
        }
        points
    }

    fn help_of(&self, effects: &[Effect], target: &Combatant) -> i64 {
        let missing_hit_points: u32 = target.hit_points().missing();
        let mut points: i64 = 0;
        for effect in effects {
            points += match effect {
                Effect::Heal { dice } => {
                    self.help_of_healing(dice.average(), missing_hit_points, target)
                }
                Effect::HealFromResource { resource } => self.help_of_healing(
                    i64::from(self.surroundings.combatant.resource_count(resource)),
                    missing_hit_points,
                    target,
                ),
                Effect::GrantTemporaryHitPoints { dice }
                    if target.hit_points().temporary() == 0 && self.is_fight_near() =>
                {
                    dice.average() / 2
                }
                Effect::GrantAction if self.can_still_reach_someone() => {
                    EffectAppraiser::VALUE_OF_AN_ACTION
                }
                Effect::GrantAttacks { count, .. } if self.can_still_reach_someone() => {
                    i64::from(*count) * EffectAppraiser::VALUE_OF_AN_ATTACK
                }
                Effect::EndCondition { condition } if target.conditions().has_kind(*condition) => {
                    EffectAppraiser::VALUE_OF_ENDING_A_CONDITION
                }
                Effect::EndFirstCondition { conditions }
                    if conditions.iter().any(|condition: &ConditionKind| {
                        target.conditions().has_kind(*condition)
                    }) =>
                {
                    EffectAppraiser::VALUE_OF_ENDING_A_CONDITION
                }
                Effect::Stabilize if matches!(target.life_state(), LifeState::Dying { .. }) => {
                    EffectAppraiser::VALUE_OF_SAVING_A_FALLEN_ALLY / 2
                }
                Effect::StartLastingEffects {
                    lasting_effect_group,
                } => self.help_of_group(lasting_effect_group, target),
                _ => 0,
            };
        }
        points
    }

    fn help_of_healing(
        &self,
        average_healing: i64,
        missing_hit_points: u32,
        target: &Combatant,
    ) -> i64 {
        if target.life_state() == LifeState::Dead {
            return 0;
        }
        let is_badly_hurt: bool = target.hit_points().current()
            < target.hit_points().maximum() / EffectAppraiser::HIT_POINT_DIVISOR_FOR_BADLY_HURT;
        if !is_badly_hurt || average_healing <= 0 {
            return 0;
        }
        let mut points: i64 = average_healing.min(i64::from(missing_hit_points));
        if target.is_down() {
            points += EffectAppraiser::VALUE_OF_SAVING_A_FALLEN_ALLY;
        }
        points
    }

    fn help_of_group(&self, group: &LastingEffectGroup, target: &Combatant) -> i64 {
        if target.is_down()
            || target.active_effects().has_effect(&group.effect_id)
            || !self.is_fight_near()
        {
            return 0;
        }
        let mut points: i64 = 0;
        for lasting_effect in &group.effects {
            points += match lasting_effect {
                LastingEffect::RollBonus { .. }
                | LastingEffect::AttackRollBonus { .. }
                | LastingEffect::SavingThrowBonus { .. } => EffectAppraiser::VALUE_OF_A_BONUS_DIE,
                LastingEffect::ArmorClassBonus { amount } => {
                    i64::from(*amount) * EffectAppraiser::VALUE_OF_AN_ARMOR_CLASS_POINT
                }
                LastingEffect::BaseArmorClassWithoutArmor { amount }
                | LastingEffect::MinimumArmorClass { amount } => {
                    i64::from(amount.saturating_sub(target.armor_class()))
                        * EffectAppraiser::VALUE_OF_AN_ARMOR_CLASS_POINT
                }
                LastingEffect::AttackersHaveDisadvantage
                | LastingEffect::AttackAdvantage { .. } => EffectAppraiser::VALUE_OF_ADVANTAGE,
                LastingEffect::DamageResistance { .. } | LastingEffect::DamageImmunity { .. } => {
                    EffectAppraiser::VALUE_OF_RESISTANCE
                }
                LastingEffect::WeaponDamageBonus { amount, .. } => {
                    i64::from(*amount) * EffectAppraiser::USUAL_HITS_WITH_A_LASTING_BONUS
                }
                LastingEffect::WeaponHitEffects { effects, .. }
                    if self.can_still_reach_someone() =>
                {
                    self.average_damage(effects, target)
                }
                _ => 0,
            };
        }
        points
    }

    fn is_fight_near(&self) -> bool {
        self.surroundings
            .distance_to_nearest_enemy_from(self.surroundings.combatant.position())
            <= EffectAppraiser::RANGE_THAT_CALLS_FOR_PREPARATION_IN_FEET
    }

    fn can_still_reach_someone(&self) -> bool {
        match self.surroundings.nearest_enemy() {
            Some(nearest_enemy) => self.surroundings.is_next_to(nearest_enemy),
            None => false,
        }
    }

    fn adjusted_damage(amount: i64, damage_type: DamageType, target: &Combatant) -> i64 {
        let unadjusted_amount: u32 = u32::try_from(amount).unwrap_or(0);
        i64::from(
            target
                .damage_adjustment_for(damage_type, false)
                .adjusted_amount(unadjusted_amount),
        )
    }

    fn value_of_condition(condition_kind: ConditionKind, target: &Combatant) -> i64 {
        if target.conditions().has_kind(condition_kind)
            || target
                .stat_block()
                .condition_immunities
                .contains(&condition_kind)
        {
            return 0;
        }
        match condition_kind {
            ConditionKind::Incapacitated
            | ConditionKind::Paralyzed
            | ConditionKind::Petrified
            | ConditionKind::Stunned
            | ConditionKind::Unconscious
            | ConditionKind::Restrained => EffectAppraiser::VALUE_OF_A_CRIPPLING_CONDITION,
            ConditionKind::Invisible => 0,
            _ => EffectAppraiser::VALUE_OF_A_MINOR_CONDITION,
        }
    }
}
