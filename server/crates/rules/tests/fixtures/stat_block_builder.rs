use rules::actions::BasicAction;
use rules::attacks::{AttackBonus, AttackDefinition, AttackRange, DamageType};
use rules::combatants::{AbilityScores, Skill, StatBlock};
use rules::dice::DiceExpression;

pub struct StatBlockBuilder {
    stat_block: StatBlock,
}

impl StatBlockBuilder {
    pub fn new(name: &str) -> StatBlockBuilder {
        StatBlockBuilder {
            stat_block: StatBlock {
                name: String::from(name),
                ability_scores: AbilityScores {
                    strength: 10,
                    dexterity: 10,
                    constitution: 10,
                    intelligence: 10,
                    wisdom: 10,
                    charisma: 10,
                },
                proficiency_bonus: 2,
                skill_proficiencies: Vec::new(),
                armor_class: 10,
                maximum_hit_points: 10,
                speed_in_feet: 30,
                can_make_death_saving_throws: false,
                bonus_action_options: Vec::new(),
                attacks: vec![AttackDefinition {
                    name: String::from("Longsword"),
                    range: AttackRange::Melee { reach_in_feet: 5 },
                    attack_bonus: AttackBonus::Set { value: 0 },
                    damage: DiceExpression::parse("1d8+3").unwrap(),
                    damage_type: DamageType::Slashing,
                }],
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
        self.stat_block.skill_proficiencies.push(skill);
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

    pub fn additional_attack(mut self, name: &str, attack_range: AttackRange) -> StatBlockBuilder {
        self.stat_block.attacks.push(AttackDefinition {
            name: String::from(name),
            range: attack_range,
            attack_bonus: AttackBonus::Set { value: 0 },
            damage: DiceExpression::parse("1d4").unwrap(),
            damage_type: DamageType::Piercing,
        });
        self
    }

    pub fn build(self) -> StatBlock {
        self.stat_block
    }
}
