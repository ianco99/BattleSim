use rules::attacks::{AttackBonus, AttackCost, AttackDefinition, AttackRange, DamageType};
use rules::combatants::{Ability, CreatureSize, SavingThrow};
use rules::conditions::{ConditionDuration, ConditionKind};
use rules::dice::DiceExpression;
use rules::effects::{
    Effect, EffectDuration, EffectEndTrigger, EffectRequirement, LastingEffect, LastingEffectGroup,
};
use serde::Deserialize;

use crate::equipment::{WeaponCategory, WeaponMastery, WeaponWielder};
use crate::{ContentEntry, ContentProblem};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeaponDefinition {
    pub id: String,
    pub display_name: String,
    pub category: WeaponCategory,
    #[serde(default)]
    pub damage: Option<DiceExpression>,
    pub damage_type: DamageType,
    pub range: AttackRange,
    #[serde(default)]
    pub thrown_range: Option<AttackRange>,
    #[serde(default)]
    pub two_handed_damage: Option<DiceExpression>,
    #[serde(default)]
    pub is_finesse: bool,
    #[serde(default)]
    pub is_light: bool,
    #[serde(default)]
    pub is_heavy: bool,
    #[serde(default)]
    pub is_two_handed: bool,
    #[serde(default)]
    pub has_loading: bool,
    #[serde(default)]
    pub mastery: Option<WeaponMastery>,
}

impl WeaponDefinition {
    const PUSH_DISTANCE_IN_FEET: u32 = 10;
    const SLOW_AMOUNT_IN_FEET: u32 = 10;
    const BASE_DIFFICULTY_CLASS: i64 = 8;

    pub fn is_ranged(&self) -> bool {
        self.range.is_ranged()
    }

    pub fn is_monk_weapon(&self) -> bool {
        self.id == "shortsword"
            || (!self.is_ranged()
                && self.category == WeaponCategory::Simple
                && !self.is_two_handed
                && !self.is_heavy)
    }

    pub fn create_attacks(
        &self,
        wielder: &WeaponWielder,
        is_proficient: bool,
        is_mastered: bool,
    ) -> Vec<AttackDefinition> {
        let ability: Ability = wielder.ability_for(self);
        let modifier: i64 = wielder.numbers.modifier(ability);
        let mut melee_bonus: i64 = 0;
        if !self.is_ranged() && !self.is_two_handed {
            melee_bonus = wielder.damage_with_one_melee_weapon;
        }

        let mut attacks: Vec<AttackDefinition> = vec![self.create_attack(
            &self.display_name,
            self.range,
            ability,
            is_proficient,
            self.damage,
            modifier + melee_bonus,
        )];
        if let Some(thrown_range) = self.thrown_range {
            attacks.push(self.create_attack(
                &format!("{} (thrown)", self.display_name),
                thrown_range,
                ability,
                is_proficient,
                self.damage,
                modifier + melee_bonus,
            ));
        }
        if let Some(two_handed_damage) = self.two_handed_damage
            && !wielder.has_shield
        {
            attacks.push(self.create_attack(
                &format!("{} (two hands)", self.display_name),
                self.range,
                ability,
                is_proficient,
                Some(two_handed_damage),
                modifier,
            ));
        }
        if self.is_light && !self.is_ranged() && wielder.can_attack_offhand {
            let mut offhand_attack: AttackDefinition = self.create_attack(
                &format!("{} (offhand)", self.display_name),
                self.range,
                ability,
                is_proficient,
                self.damage,
                wielder.offhand_damage_modifier(ability),
            );
            offhand_attack.cost = wielder.offhand_attack_cost();
            attacks.push(offhand_attack);
        }

        for attack in &mut attacks {
            if is_mastered && let Some(mastery) = self.mastery {
                self.apply_mastery(attack, mastery, modifier, wielder);
            }
            wielder.strengthen(attack);
        }
        attacks
    }

    fn create_attack(
        &self,
        name: &str,
        range: AttackRange,
        ability: Ability,
        is_proficient: bool,
        damage: Option<DiceExpression>,
        damage_bonus: i64,
    ) -> AttackDefinition {
        let mut hit_effects: Vec<Effect> = Vec::new();
        if let Some(damage) = damage {
            hit_effects.push(Effect::Damage {
                dice: damage.strengthened(0, damage_bonus),
                damage_type: self.damage_type,
            });
        }
        AttackDefinition {
            name: name.to_string(),
            range,
            attack_bonus: AttackBonus::Calculated {
                ability,
                is_proficient,
                extra_bonus: 0,
            },
            recharge: None,
            cost: AttackCost::Action,
            is_finesse: self.is_finesse,
            hit_effects,
            miss_effects: Vec::new(),
        }
    }

    fn apply_mastery(
        &self,
        attack: &mut AttackDefinition,
        mastery: WeaponMastery,
        modifier: i64,
        wielder: &WeaponWielder,
    ) {
        match mastery {
            WeaponMastery::Cleave | WeaponMastery::Nick => {}
            WeaponMastery::Graze => {
                if modifier > 0 {
                    attack.miss_effects.push(Effect::Damage {
                        dice: DiceExpression::flat(modifier),
                        damage_type: self.damage_type,
                    });
                }
            }
            WeaponMastery::Push => attack.hit_effects.push(Effect::OnlyIf {
                requirement: EffectRequirement::TargetIsNoLargerThan {
                    size: CreatureSize::Large,
                },
                effects: vec![Effect::Push {
                    distance_in_feet: WeaponDefinition::PUSH_DISTANCE_IN_FEET,
                }],
            }),
            WeaponMastery::Sap => attack.hit_effects.push(self.mastery_effect(
                "Sap",
                LastingEffect::AttackDisadvantage,
                EffectDuration::Rounds { count: 1 },
                vec![EffectEndTrigger::TargetAttacks],
            )),
            WeaponMastery::Slow => attack.hit_effects.push(self.mastery_effect(
                "Slow",
                LastingEffect::SpeedPenalty {
                    in_feet: WeaponDefinition::SLOW_AMOUNT_IN_FEET,
                },
                EffectDuration::Rounds { count: 1 },
                Vec::new(),
            )),
            WeaponMastery::Topple => attack.hit_effects.push(Effect::RequireSavingThrow {
                saving_throw: SavingThrow {
                    ability: Ability::Constitution,
                    difficulty_class: self.topple_difficulty_class(modifier, wielder),
                },
                failure_effects: vec![Effect::ApplyCondition {
                    condition: ConditionKind::Prone,
                    duration: ConditionDuration::UntilRemoved,
                }],
                is_damage_halved_on_success: false,
            }),
            WeaponMastery::Vex => attack.hit_effects.push(self.mastery_effect(
                "Vex",
                LastingEffect::SourceHasAdvantage,
                EffectDuration::UntilEndOfNextTurn,
                vec![EffectEndTrigger::TargetIsAttackedBySource],
            )),
        }
    }

    fn mastery_effect(
        &self,
        name: &str,
        lasting_effect: LastingEffect,
        duration: EffectDuration,
        end_triggers: Vec<EffectEndTrigger>,
    ) -> Effect {
        Effect::StartLastingEffects {
            lasting_effect_group: LastingEffectGroup {
                effect_id: name.to_string(),
                duration,
                effects: vec![lasting_effect],
                repeated_saving_throw: None,
                effects_of_failing_again: Vec::new(),
                escape_check: None,
                end_triggers,
            },
        }
    }

    fn topple_difficulty_class(&self, modifier: i64, wielder: &WeaponWielder) -> u32 {
        let difficulty_class: i64 = WeaponDefinition::BASE_DIFFICULTY_CLASS
            + modifier
            + i64::from(wielder.numbers.proficiency_bonus());
        u32::try_from(difficulty_class).unwrap_or(0)
    }
}

impl ContentEntry for WeaponDefinition {
    const FOLDER_NAME: &'static str = "weapons";

    fn id(&self) -> &str {
        &self.id
    }

    fn check(&self) -> Result<(), ContentProblem> {
        if self.display_name.trim().is_empty() {
            return Err(ContentProblem::EmptyDisplayName);
        }
        Ok(())
    }
}
