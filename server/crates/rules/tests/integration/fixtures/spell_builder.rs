use rules::actions::{ActionCost, ActionTargeting, CastingTime, ReactionTrigger};
use rules::areas::LastingArea;
use rules::attacks::DamageType;
use rules::battlefields::AreaShape;
use rules::combatants::{Ability, CreatureType};
use rules::conditions::ConditionKind;
use rules::dice::DiceExpression;
use rules::effects::{Effect, EffectDuration, EffectEndTrigger, EffectRequirement, LastingEffect};
use rules::spells::{
    RepeatTargets, Spell, SpellAttackKind, SpellRange, SpellRepeat, SpellResolution, SpellScaling,
};

pub struct SpellBuilder {
    spell: Spell,
}

impl SpellBuilder {
    const ONE_MINUTE_OF_CONCENTRATION: EffectDuration =
        EffectDuration::Concentration { rounds: 10 };

    fn new(
        name: &str,
        level: u32,
        range: SpellRange,
        targeting: ActionTargeting,
        resolution: SpellResolution,
        effects: Vec<Effect>,
    ) -> SpellBuilder {
        SpellBuilder {
            spell: Spell {
                id: name.to_lowercase().replace(' ', "-"),
                name: String::from(name),
                level,
                casting_time: CastingTime::Action,
                reaction_triggers: Vec::new(),
                is_verbal: true,
                range,
                targeting,
                resolution,
                effects,
                lasting_effects: Vec::new(),
                lasting_requirements: Vec::new(),
                lasting_effects_after_failing_again: Vec::new(),
                later_saving_throw: None,
                duration: EffectDuration::Instantaneous,
                end_triggers: Vec::new(),
                escape_ability: None,
                lasting_area: None,
                is_spellcasting_modifier_added: false,
                scaling: SpellScaling {
                    additional_dice: 1,
                    additional_amount: 0,
                    additional_targets: 0,
                    slot_levels_per_upgrade: 1,
                },
                repeat: None,
                outlasts_its_targets: false,
            },
        }
    }

    pub fn fire_bolt() -> SpellBuilder {
        SpellBuilder::new(
            "Fire Bolt",
            0,
            SpellRange::Distance { in_feet: 120 },
            SpellBuilder::creatures(1, false),
            SpellResolution::AttackRoll {
                kind: SpellAttackKind::Ranged,
            },
            SpellBuilder::damage("1d10", DamageType::Fire),
        )
    }

    pub fn sacred_flame() -> SpellBuilder {
        SpellBuilder::new(
            "Sacred Flame",
            0,
            SpellRange::Distance { in_feet: 60 },
            SpellBuilder::creatures(1, true),
            SpellResolution::SavingThrow {
                ability: Ability::Dexterity,
                is_damage_halved_on_success: false,
                is_repeated_each_turn: false,
            },
            SpellBuilder::damage("1d8", DamageType::Radiant),
        )
    }

    pub fn magic_missile() -> SpellBuilder {
        SpellBuilder::new(
            "Magic Missile",
            1,
            SpellRange::Distance { in_feet: 120 },
            SpellBuilder::creatures(3, true),
            SpellResolution::Automatic,
            SpellBuilder::damage("1d4+1", DamageType::Force),
        )
        .more_targets_when_upcast()
        .repeats_targets()
    }

    pub fn inflict_wounds() -> SpellBuilder {
        SpellBuilder::new(
            "Inflict Wounds",
            1,
            SpellRange::Touch,
            SpellBuilder::creatures(1, false),
            SpellResolution::AttackRoll {
                kind: SpellAttackKind::Melee,
            },
            SpellBuilder::damage("3d10", DamageType::Necrotic),
        )
    }

    pub fn healing_word() -> SpellBuilder {
        let mut builder: SpellBuilder = SpellBuilder::new(
            "Healing Word",
            1,
            SpellRange::Distance { in_feet: 60 },
            SpellBuilder::creatures(1, true),
            SpellResolution::Automatic,
            vec![Effect::Heal {
                dice: DiceExpression::parse("1d4").unwrap(),
            }],
        );
        builder.spell.casting_time = CastingTime::BonusAction;
        builder.spell.is_spellcasting_modifier_added = true;
        builder
    }

    pub fn scorching_ray() -> SpellBuilder {
        SpellBuilder::new(
            "Scorching Ray",
            2,
            SpellRange::Distance { in_feet: 120 },
            SpellBuilder::creatures(3, false),
            SpellResolution::AttackRoll {
                kind: SpellAttackKind::Ranged,
            },
            SpellBuilder::damage("2d6", DamageType::Fire),
        )
        .more_targets_when_upcast()
        .repeats_targets()
    }

    pub fn fireball() -> SpellBuilder {
        SpellBuilder::area(
            "Fireball",
            SpellRange::Distance { in_feet: 150 },
            AreaShape::Sphere { radius_in_feet: 20 },
        )
    }

    pub fn burning_cone() -> SpellBuilder {
        SpellBuilder::area(
            "Burning Cone",
            SpellRange::Caster,
            AreaShape::Cone { length_in_feet: 15 },
        )
    }

    pub fn burning_ground(shape: AreaShape, lasting_area: LastingArea) -> SpellBuilder {
        let range: SpellRange = if shape.starts_at_its_user() {
            SpellRange::Caster
        } else {
            SpellRange::Distance { in_feet: 120 }
        };
        let mut builder: SpellBuilder = SpellBuilder::area("Burning Ground", range, shape);
        builder.spell.duration = SpellBuilder::ONE_MINUTE_OF_CONCENTRATION;
        builder.spell.lasting_area = Some(lasting_area);
        builder
    }

    pub fn sparing_allies(mut self) -> SpellBuilder {
        if let ActionTargeting::Area {
            is_sparing_allies, ..
        } = &mut self.spell.targeting
        {
            *is_sparing_allies = true;
        }
        self
    }

    pub fn restraining_until_freed(mut self) -> SpellBuilder {
        self.spell.lasting_effects = vec![LastingEffect::ImposeCondition {
            condition: ConditionKind::Restrained,
        }];
        self.spell.escape_ability = Some(Ability::Strength);
        self
    }

    pub fn bless() -> SpellBuilder {
        SpellBuilder::new(
            "Bless",
            1,
            SpellRange::Distance { in_feet: 30 },
            SpellBuilder::creatures(3, false),
            SpellResolution::Automatic,
            Vec::new(),
        )
        .lasting(
            SpellBuilder::ONE_MINUTE_OF_CONCENTRATION,
            LastingEffect::RollBonus {
                dice: DiceExpression::parse("1d4").unwrap(),
            },
        )
        .more_targets_when_upcast()
    }

    pub fn bane() -> SpellBuilder {
        SpellBuilder::new(
            "Bane",
            1,
            SpellRange::Distance { in_feet: 30 },
            SpellBuilder::creatures(3, true),
            SpellResolution::SavingThrow {
                ability: Ability::Charisma,
                is_damage_halved_on_success: false,
                is_repeated_each_turn: false,
            },
            Vec::new(),
        )
        .lasting(
            SpellBuilder::ONE_MINUTE_OF_CONCENTRATION,
            LastingEffect::RollPenalty {
                dice: DiceExpression::parse("1d4").unwrap(),
            },
        )
        .more_targets_when_upcast()
    }

    pub fn hold_person() -> SpellBuilder {
        SpellBuilder::new(
            "Hold Person",
            2,
            SpellRange::Distance { in_feet: 60 },
            ActionTargeting::Creatures {
                count: 1,
                can_repeat_targets: false,
                is_sight_required: true,
                creature_type: Some(CreatureType::Humanoid),
            },
            SpellResolution::SavingThrow {
                ability: Ability::Wisdom,
                is_damage_halved_on_success: false,
                is_repeated_each_turn: true,
            },
            Vec::new(),
        )
        .lasting(
            SpellBuilder::ONE_MINUTE_OF_CONCENTRATION,
            LastingEffect::ImposeCondition {
                condition: ConditionKind::Paralyzed,
            },
        )
        .more_targets_when_upcast()
    }

    pub fn shield() -> SpellBuilder {
        let mut builder: SpellBuilder = SpellBuilder::new(
            "Shield",
            1,
            SpellRange::Caster,
            ActionTargeting::Oneself,
            SpellResolution::Automatic,
            Vec::new(),
        )
        .lasting(
            EffectDuration::Rounds { count: 1 },
            LastingEffect::ArmorClassBonus { amount: 5 },
        )
        .lasting(
            EffectDuration::Rounds { count: 1 },
            LastingEffect::ImmunityToSpell {
                spell_id: String::from("magic-missile"),
            },
        );
        builder.spell.casting_time = CastingTime::Reaction;
        builder.spell.reaction_triggers = vec![
            ReactionTrigger::HitByAttack,
            ReactionTrigger::TargetedBySpell {
                spell_id: String::from("magic-missile"),
            },
        ];
        builder
    }

    pub fn shield_of_faith() -> SpellBuilder {
        SpellBuilder::new(
            "Shield of Faith",
            1,
            SpellRange::Distance { in_feet: 60 },
            SpellBuilder::creatures(1, false),
            SpellResolution::Automatic,
            Vec::new(),
        )
        .lasting(
            EffectDuration::Concentration { rounds: 100 },
            LastingEffect::ArmorClassBonus { amount: 2 },
        )
        .casting_time(CastingTime::BonusAction)
    }

    pub fn guiding_bolt() -> SpellBuilder {
        SpellBuilder::new(
            "Guiding Bolt",
            1,
            SpellRange::Distance { in_feet: 120 },
            SpellBuilder::creatures(1, false),
            SpellResolution::AttackRoll {
                kind: SpellAttackKind::Ranged,
            },
            SpellBuilder::damage("4d6", DamageType::Radiant),
        )
        .lasting(
            EffectDuration::UntilEndOfNextTurn,
            LastingEffect::AttackersHaveAdvantage,
        )
        .end_triggers(vec![EffectEndTrigger::TargetIsAttacked])
    }

    pub fn invisibility() -> SpellBuilder {
        SpellBuilder::new(
            "Invisibility",
            2,
            SpellRange::Touch,
            SpellBuilder::creatures(1, false),
            SpellResolution::Automatic,
            Vec::new(),
        )
        .lasting(
            EffectDuration::Concentration { rounds: 600 },
            LastingEffect::ImposeCondition {
                condition: ConditionKind::Invisible,
            },
        )
        .end_triggers(vec![
            EffectEndTrigger::TargetAttacks,
            EffectEndTrigger::TargetCastsSpell,
            EffectEndTrigger::TargetDealsDamage,
        ])
        .more_targets_when_upcast()
    }

    pub fn end_triggers(mut self, end_triggers: Vec<EffectEndTrigger>) -> SpellBuilder {
        self.spell.end_triggers = end_triggers;
        self
    }

    pub fn duration(mut self, duration: EffectDuration) -> SpellBuilder {
        self.spell.duration = duration;
        self
    }

    pub fn casting_time(mut self, casting_time: CastingTime) -> SpellBuilder {
        self.spell.casting_time = casting_time;
        self
    }

    pub fn silent(mut self) -> SpellBuilder {
        self.spell.is_verbal = false;
        self
    }

    pub fn effects(mut self, effects: Vec<Effect>) -> SpellBuilder {
        self.spell.effects = effects;
        self
    }

    pub fn build(self) -> Spell {
        self.spell
    }

    fn area(name: &str, range: SpellRange, shape: AreaShape) -> SpellBuilder {
        SpellBuilder::new(
            name,
            3,
            range,
            ActionTargeting::Area {
                shape,
                is_sparing_allies: false,
            },
            SpellResolution::SavingThrow {
                ability: Ability::Dexterity,
                is_damage_halved_on_success: true,
                is_repeated_each_turn: false,
            },
            SpellBuilder::damage("2d6", DamageType::Fire),
        )
    }

    pub fn shimmering_step() -> SpellBuilder {
        SpellBuilder::new(
            "Shimmering Step",
            1,
            SpellRange::Distance { in_feet: 30 },
            ActionTargeting::Space,
            SpellResolution::Automatic,
            Vec::new(),
        )
        .cast_as_bonus_action()
    }

    pub fn automatic(name: &str, effects: Vec<Effect>) -> SpellBuilder {
        SpellBuilder::new(
            name,
            1,
            SpellRange::Distance { in_feet: 60 },
            SpellBuilder::creatures(1, false),
            SpellResolution::Automatic,
            effects,
        )
    }

    pub fn boon(name: &str, lasting_effect: LastingEffect) -> SpellBuilder {
        let mut boon: SpellBuilder = SpellBuilder::automatic(name, Vec::new())
            .enduring(EffectDuration::Rounds { count: 10 });
        boon.spell.lasting_effects = vec![lasting_effect];
        boon
    }

    pub fn slumber() -> SpellBuilder {
        let mut slumber: SpellBuilder = SpellBuilder::boon(
            "Slumber",
            LastingEffect::ImposeCondition {
                condition: ConditionKind::Unconscious,
            },
        );
        slumber.spell.targeting = ActionTargeting::Area {
            shape: AreaShape::Sphere { radius_in_feet: 20 },
            is_sparing_allies: false,
        };
        slumber.spell.resolution = SpellResolution::HitPointPool {
            dice: DiceExpression::parse("5d8").unwrap(),
        };
        slumber.spell.lasting_requirements = vec![EffectRequirement::TargetIsNot {
            creature_type: CreatureType::Undead,
        }];
        slumber.spell.scaling.additional_dice = 2;
        slumber
    }

    pub fn drowsiness() -> SpellBuilder {
        let mut drowsiness: SpellBuilder = SpellBuilder::boon(
            "Drowsiness",
            LastingEffect::ImposeCondition {
                condition: ConditionKind::Incapacitated,
            },
        );
        drowsiness.spell.resolution = SpellResolution::SavingThrow {
            ability: Ability::Wisdom,
            is_damage_halved_on_success: false,
            is_repeated_each_turn: true,
        };
        drowsiness.spell.lasting_effects_after_failing_again =
            vec![LastingEffect::ImposeCondition {
                condition: ConditionKind::Unconscious,
            }];
        drowsiness
    }

    pub fn word_of_stunning() -> SpellBuilder {
        let mut word: SpellBuilder = SpellBuilder::boon(
            "Word of Stunning",
            LastingEffect::ImposeCondition {
                condition: ConditionKind::Stunned,
            },
        );
        word.spell.lasting_requirements =
            vec![EffectRequirement::TargetHasAtMost { hit_points: 50 }];
        word.spell.later_saving_throw = Some(Ability::Constitution);
        word
    }

    pub fn dancing_blade() -> SpellBuilder {
        SpellBuilder::new(
            "Dancing Blade",
            1,
            SpellRange::Distance { in_feet: 60 },
            SpellBuilder::creatures(1, true),
            SpellResolution::AttackRoll {
                kind: SpellAttackKind::Melee,
            },
            SpellBuilder::damage("1d8", DamageType::Force),
        )
        .cast_as_bonus_action()
        .enduring(EffectDuration::Rounds { count: 2 })
        .repeated(ActionCost::BonusAction, RepeatTargets::Any)
    }

    pub fn burning_metal() -> SpellBuilder {
        SpellBuilder::new(
            "Burning Metal",
            1,
            SpellRange::Distance { in_feet: 60 },
            SpellBuilder::creatures(1, true),
            SpellResolution::Automatic,
            SpellBuilder::damage("2d8", DamageType::Fire),
        )
        .enduring(SpellBuilder::ONE_MINUTE_OF_CONCENTRATION)
        .repeated(ActionCost::BonusAction, RepeatTargets::Same)
    }

    pub fn quarry() -> SpellBuilder {
        let mut quarry: SpellBuilder = SpellBuilder::new(
            "Quarry",
            1,
            SpellRange::Distance { in_feet: 90 },
            SpellBuilder::creatures(1, true),
            SpellResolution::Automatic,
            Vec::new(),
        )
        .cast_as_bonus_action()
        .enduring(SpellBuilder::ONE_MINUTE_OF_CONCENTRATION)
        .repeated(ActionCost::BonusAction, RepeatTargets::NewOnceFallen);
        quarry.spell.lasting_effects = vec![LastingEffect::ExtraDamageFromSource {
            dice: DiceExpression::parse("1d6").unwrap(),
            damage_type: DamageType::Force,
        }];
        quarry
    }

    pub fn draining_blade() -> SpellBuilder {
        let mut effects: Vec<Effect> = SpellBuilder::damage("3d6", DamageType::Necrotic);
        effects.push(Effect::HealSourceByDamage {
            damage_type: Some(DamageType::Necrotic),
            is_halved: true,
        });
        SpellBuilder::new(
            "Draining Blade",
            1,
            SpellRange::Touch,
            SpellBuilder::creatures(1, false),
            SpellResolution::AttackRoll {
                kind: SpellAttackKind::Melee,
            },
            effects,
        )
        .cast_as_bonus_action()
        .enduring(SpellBuilder::ONE_MINUTE_OF_CONCENTRATION)
        .repeated(ActionCost::Action, RepeatTargets::Any)
    }

    pub fn idle_when_cast(mut self) -> SpellBuilder {
        if let Some(repeat) = &mut self.spell.repeat {
            repeat.is_idle_when_cast = true;
        }
        self
    }

    pub fn upgraded_every(mut self, slot_levels: u32) -> SpellBuilder {
        self.spell.scaling.slot_levels_per_upgrade = slot_levels;
        self
    }

    fn cast_as_bonus_action(mut self) -> SpellBuilder {
        self.spell.casting_time = CastingTime::BonusAction;
        self
    }

    fn enduring(mut self, duration: EffectDuration) -> SpellBuilder {
        self.spell.duration = duration;
        self
    }

    fn repeated(mut self, cost: ActionCost, targets: RepeatTargets) -> SpellBuilder {
        self.spell.repeat = Some(SpellRepeat {
            cost,
            targets,
            is_idle_when_cast: false,
        });
        self
    }

    fn more_targets_when_upcast(mut self) -> SpellBuilder {
        self.spell.scaling = SpellScaling {
            additional_dice: 0,
            additional_amount: 0,
            additional_targets: 1,
            slot_levels_per_upgrade: 1,
        };
        self
    }

    fn repeats_targets(mut self) -> SpellBuilder {
        if let ActionTargeting::Creatures {
            can_repeat_targets, ..
        } = &mut self.spell.targeting
        {
            *can_repeat_targets = true;
        }
        self
    }

    fn lasting(mut self, duration: EffectDuration, effect: LastingEffect) -> SpellBuilder {
        self.spell.duration = duration;
        self.spell.lasting_effects.push(effect);
        self
    }

    fn creatures(count: u32, is_sight_required: bool) -> ActionTargeting {
        ActionTargeting::Creatures {
            count,
            can_repeat_targets: false,
            is_sight_required,
            creature_type: None,
        }
    }

    fn damage(dice: &str, damage_type: DamageType) -> Vec<Effect> {
        vec![Effect::Damage {
            dice: DiceExpression::parse(dice).unwrap(),
            damage_type,
        }]
    }
}
