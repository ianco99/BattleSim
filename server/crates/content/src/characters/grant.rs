use rules::actions::{BasicAction, SpecialActionDefinition};
use rules::attacks::{AttackCost, AttackFilter, DamageType};
use rules::combatants::{Ability, CreatureTrait, ResourcePool, Skill};
use rules::conditions::ConditionKind;
use rules::effects::Effect;
use serde::Deserialize;

use crate::characters::LeveledSpells;
use crate::equipment::{ArmorCategory, WeaponCategory};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Grant {
    AbilityScoreIncrease {
        ability: Ability,
        amount: u32,
    },
    AbilityScorePoints {
        count: u32,
    },
    AbilityScoreMaximum {
        maximum: u32,
    },
    ArmorClassWithArmor {
        amount: u32,
    },
    ArmorTraining {
        categories: Vec<ArmorCategory>,
    },
    AttackRollBonus {
        amount: i64,
        filter: AttackFilter,
    },
    BonusActionOption(BasicAction),
    ConditionImmunities(Vec<ConditionKind>),
    DamageImmunities(Vec<DamageType>),
    DamageResistances(Vec<DamageType>),
    DamageWithOneMeleeWeapon {
        amount: i64,
    },
    DexterityWeapons,
    Expertise {
        count: u32,
    },
    ExtraAttacks {
        count: u32,
    },
    HitEffects {
        effects: Vec<Effect>,
        filter: AttackFilter,
    },
    HitPoints {
        amount: u32,
    },
    LeveledSpells(Vec<LeveledSpells>),
    ModifierOnCantrips,
    ModifierOnOffhandDamage,
    ModifierOnSpell {
        spell_id: String,
    },
    Resource(ResourcePool),
    SavingThrowProficiencies(Vec<Ability>),
    SkillChoices {
        count: u32,
    },
    SkillProficiencies(Vec<Skill>),
    SpecialAction(SpecialActionDefinition),
    Speed {
        in_feet: u32,
        #[serde(default)]
        is_lost_in_armor: bool,
        #[serde(default)]
        is_lost_in_heavy_armor: bool,
    },
    SpellListAdditions(Vec<String>),
    Spells(Vec<String>),
    Trait(CreatureTrait),
    UnarmedStrike {
        die_sides: u32,
        bonus_attack_cost: AttackCost,
    },
    UnarmoredDefense {
        base: u32,
        abilities: Vec<Ability>,
        can_use_shield: bool,
    },
    WeaponTraining {
        #[serde(default)]
        categories: Vec<WeaponCategory>,
        #[serde(default)]
        weapon_ids: Vec<String>,
    },
}
