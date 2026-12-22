use rules::actions::ActionCost;
use rules::attacks::DamageType;
use rules::battlefields::AreaShape;
use rules::combatants::Ability;
use rules::dice::DiceExpression;
use rules::effects::Effect;
use rules::spells::{
    Spell, SpellAttackKind, SpellRange, SpellResolution, SpellScaling, SpellTargeting,
};

pub struct SpellBuilder {
    spell: Spell,
}

impl SpellBuilder {
    fn new(
        name: &str,
        level: u32,
        range: SpellRange,
        targeting: SpellTargeting,
        resolution: SpellResolution,
        effect: Effect,
    ) -> SpellBuilder {
        SpellBuilder {
            spell: Spell {
                name: String::from(name),
                level,
                casting_time: ActionCost::Action,
                is_verbal: true,
                range,
                targeting,
                resolution,
                effects: vec![effect],
                is_spellcasting_modifier_added: false,
                scaling: SpellScaling {
                    additional_dice: 1,
                    additional_targets: 0,
                },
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
            Effect::Heal {
                dice: DiceExpression::parse("1d4").unwrap(),
            },
        );
        builder.spell.casting_time = ActionCost::BonusAction;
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

    pub fn casting_time(mut self, casting_time: ActionCost) -> SpellBuilder {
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
            SpellTargeting::Area { shape },
            SpellResolution::SavingThrow {
                ability: Ability::Dexterity,
                is_damage_halved_on_success: true,
            },
            SpellBuilder::damage("2d6", DamageType::Fire),
        )
    }

    fn more_targets_when_upcast(mut self) -> SpellBuilder {
        self.spell.scaling = SpellScaling {
            additional_dice: 0,
            additional_targets: 1,
        };
        self
    }

    fn creatures(count: u32, is_sight_required: bool) -> SpellTargeting {
        SpellTargeting::Creatures {
            count,
            is_sight_required,
        }
    }

    fn damage(dice: &str, damage_type: DamageType) -> Effect {
        Effect::Damage {
            dice: DiceExpression::parse(dice).unwrap(),
            damage_type,
        }
    }
}
