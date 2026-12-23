use rules::actions::{BasicAction, Recharge, SpecialActionDefinition};
use rules::attacks::{
    AttackBonus, AttackCost, AttackDefinition, AttackRange, DamageAffinities, DamageType,
    Multiattack, MultiattackPart,
};
use rules::combatants::{
    Ability, AbilityScores, CreatureSize, CreatureTrait, CreatureType, ResourcePool, Skill,
    SkillProficiency, StatBlock,
};
use rules::conditions::ConditionKind;
use rules::dice::DiceExpression;
use rules::effects::Effect;
use rules::spells::Spellcasting;

#[derive(Clone)]
pub struct StatBlockBuilder {
    stat_block: StatBlock,
}

impl StatBlockBuilder {
    pub fn new(name: &str) -> StatBlockBuilder {
        StatBlockBuilder {
            stat_block: StatBlock {
                name: String::from(name),
                size: CreatureSize::Medium,
                creature_type: CreatureType::Humanoid,
                ability_scores: AbilityScores {
                    strength: 10,
                    dexterity: 10,
                    constitution: 10,
                    intelligence: 10,
                    wisdom: 10,
                    charisma: 10,
                },
                proficiency_bonus: 2,
                saving_throw_proficiencies: Vec::new(),
                skill_proficiencies: Vec::new(),
                armor_class: 10,
                is_wearing_armor: false,
                maximum_hit_points: 10,
                initiative_bonus: None,
                speed_in_feet: 30,
                special_speeds: Vec::new(),
                damage_affinities: DamageAffinities::default(),
                condition_immunities: Vec::new(),
                is_immune_to_exhaustion: false,
                can_make_death_saving_throws: false,
                traits: Vec::new(),
                resources: Vec::new(),
                bonus_action_options: Vec::new(),
                attacks: vec![AttackDefinition {
                    name: String::from("Longsword"),
                    range: AttackRange::Melee { reach_in_feet: 5 },
                    attack_bonus: AttackBonus::Set { value: 0 },
                    recharge: None,
                    cost: AttackCost::Action,
                    is_finesse: false,
                    miss_effects: Vec::new(),
                    hit_effects: vec![Effect::Damage {
                        dice: DiceExpression::parse("1d8+3").unwrap(),
                        damage_type: DamageType::Slashing,
                    }],
                }],
                multiattack: Multiattack::default(),
                special_actions: Vec::new(),
                spellcasting: None,
            },
        }
    }

    pub fn armor_class(mut self, armor_class: u32) -> StatBlockBuilder {
        self.stat_block.armor_class = armor_class;
        self
    }

    pub fn hit_points(mut self, maximum_hit_points: u32) -> StatBlockBuilder {
        self.stat_block.maximum_hit_points = maximum_hit_points;
        self
    }

    pub fn speed(mut self, speed_in_feet: u32) -> StatBlockBuilder {
        self.stat_block.speed_in_feet = speed_in_feet;
        self
    }

    pub fn attack_name(mut self, name: &str) -> StatBlockBuilder {
        self.stat_block.attacks[0].name = String::from(name);
        self
    }

    pub fn attack_range(mut self, attack_range: AttackRange) -> StatBlockBuilder {
        self.stat_block.attacks[0].range = attack_range;
        self
    }

    pub fn strength(mut self, strength: u32) -> StatBlockBuilder {
        self.stat_block.ability_scores.strength = strength;
        self
    }

    pub fn dexterity(mut self, dexterity: u32) -> StatBlockBuilder {
        self.stat_block.ability_scores.dexterity = dexterity;
        self
    }

    pub fn wisdom(mut self, wisdom: u32) -> StatBlockBuilder {
        self.stat_block.ability_scores.wisdom = wisdom;
        self
    }

    pub fn skill_proficiency(mut self, skill: Skill) -> StatBlockBuilder {
        self.stat_block.skill_proficiencies.push(SkillProficiency {
            skill,
            is_expert: false,
        });
        self
    }

    pub fn constitution(mut self, constitution: u32) -> StatBlockBuilder {
        self.stat_block.ability_scores.constitution = constitution;
        self
    }

    pub fn saving_throw_proficiency(mut self, ability: Ability) -> StatBlockBuilder {
        self.stat_block.saving_throw_proficiencies.push(ability);
        self
    }

    pub fn size(mut self, size: CreatureSize) -> StatBlockBuilder {
        self.stat_block.size = size;
        self
    }

    pub fn creature_type(mut self, creature_type: CreatureType) -> StatBlockBuilder {
        self.stat_block.creature_type = creature_type;
        self
    }

    pub fn damage_affinities(mut self, damage_affinities: DamageAffinities) -> StatBlockBuilder {
        self.stat_block.damage_affinities = damage_affinities;
        self
    }

    pub fn immune_to(mut self, condition_kind: ConditionKind) -> StatBlockBuilder {
        self.stat_block.condition_immunities.push(condition_kind);
        self
    }

    pub fn immune_to_exhaustion(mut self) -> StatBlockBuilder {
        self.stat_block.is_immune_to_exhaustion = true;
        self
    }

    pub fn hit_effects(mut self, hit_effects: Vec<Effect>) -> StatBlockBuilder {
        self.stat_block.attacks[0].hit_effects = hit_effects;
        self
    }

    pub fn proficiency_bonus(mut self, proficiency_bonus: u32) -> StatBlockBuilder {
        self.stat_block.proficiency_bonus = proficiency_bonus;
        self
    }

    pub fn attack_bonus(mut self, attack_bonus: AttackBonus) -> StatBlockBuilder {
        self.stat_block.attacks[0].attack_bonus = attack_bonus;
        self
    }

    pub fn set_attack_bonus(self, value: i64) -> StatBlockBuilder {
        self.attack_bonus(AttackBonus::Set { value })
    }

    pub fn makes_death_saving_throws(mut self) -> StatBlockBuilder {
        self.stat_block.can_make_death_saving_throws = true;
        self
    }

    pub fn bonus_action_option(mut self, basic_action: BasicAction) -> StatBlockBuilder {
        self.stat_block.bonus_action_options.push(basic_action);
        self
    }

    pub fn attack_recharge(mut self, lowest_roll: u32) -> StatBlockBuilder {
        self.stat_block.attacks[0].recharge = Some(Recharge { lowest_roll });
        self
    }

    pub fn multiattack_part(mut self, attack_names: &[&str], count: u32) -> StatBlockBuilder {
        let mut parts: Vec<MultiattackPart> = self.stat_block.multiattack.parts().to_vec();
        let mut owned_attack_names: Vec<String> = Vec::new();
        for attack_name in attack_names {
            owned_attack_names.push(String::from(*attack_name));
        }
        parts.push(MultiattackPart {
            option_names: owned_attack_names,
            count,
            is_tradable_for_maneuver: false,
        });
        self.stat_block.multiattack = Multiattack::new(parts);
        self
    }

    pub fn attacks_tradable_for_maneuvers(mut self, count: u32) -> StatBlockBuilder {
        self.stat_block.multiattack = Multiattack::new(vec![MultiattackPart {
            option_names: vec![self.stat_block.attacks[0].name.clone()],
            count,
            is_tradable_for_maneuver: true,
        }]);
        self
    }

    pub fn creature_trait(mut self, creature_trait: CreatureTrait) -> StatBlockBuilder {
        self.stat_block.traits.push(creature_trait);
        self
    }

    pub fn special_action(mut self, special_action: SpecialActionDefinition) -> StatBlockBuilder {
        self.stat_block.special_actions.push(special_action);
        self
    }

    pub fn spellcasting(mut self, spellcasting: Spellcasting) -> StatBlockBuilder {
        self.stat_block.spellcasting = Some(spellcasting);
        self
    }

    pub fn additional_attack(mut self, name: &str, attack_range: AttackRange) -> StatBlockBuilder {
        self.stat_block.attacks.push(AttackDefinition {
            name: String::from(name),
            range: attack_range,
            attack_bonus: AttackBonus::Set { value: 0 },
            recharge: None,
            cost: AttackCost::Action,
            is_finesse: false,
            miss_effects: Vec::new(),
            hit_effects: vec![Effect::Damage {
                dice: DiceExpression::parse("1d4").unwrap(),
                damage_type: DamageType::Piercing,
            }],
        });
        self
    }

    pub fn attack_cost(mut self, attack_name: &str, cost: AttackCost) -> StatBlockBuilder {
        for attack in &mut self.stat_block.attacks {
            if attack.name == attack_name {
                attack.cost = cost;
            }
        }
        self
    }

    pub fn finesse_attack(mut self) -> StatBlockBuilder {
        self.stat_block.attacks[0].is_finesse = true;
        self
    }

    pub fn miss_effects(mut self, miss_effects: Vec<Effect>) -> StatBlockBuilder {
        self.stat_block.attacks[0].miss_effects = miss_effects;
        self
    }

    pub fn wearing_armor(mut self) -> StatBlockBuilder {
        self.stat_block.is_wearing_armor = true;
        self
    }

    pub fn resource(mut self, name: &str, maximum: u32) -> StatBlockBuilder {
        self.stat_block.resources.push(ResourcePool {
            name: String::from(name),
            maximum,
            is_regained_each_turn: false,
        });
        self
    }

    pub fn resource_each_turn(mut self, name: &str, maximum: u32) -> StatBlockBuilder {
        self.stat_block.resources.push(ResourcePool {
            name: String::from(name),
            maximum,
            is_regained_each_turn: true,
        });
        self
    }

    pub fn build(self) -> StatBlock {
        self.stat_block
    }
}
