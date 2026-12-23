use content::ContentLibrary;
use rules::attacks::{
    AttackBonus, AttackCost, AttackDefinition, AttackRange, DamageAffinities, DamageType,
    Multiattack,
};
use rules::combatants::{Ability, AbilityScores, CreatureSize, CreatureType, StatBlock};
use rules::dice::DiceExpression;
use rules::effects::Effect;
use rules::spells::{Spell, SpellSlots, Spellcasting};

pub struct HeroRoster<'library> {
    library: &'library ContentLibrary,
}

impl<'library> HeroRoster<'library> {
    const CASTER_LEVEL: u32 = 5;
    const CASTER_PROFICIENCY_BONUS: u32 = 3;
    const CASTER_SPELL_SLOTS: [u32; 3] = [4, 3, 2];
    const WIZARD_SPELL_IDS: [&'static str; 9] = [
        "fire-bolt",
        "poison-spray",
        "magic-missile",
        "burning-hands",
        "shield",
        "hold-person",
        "scorching-ray",
        "fireball",
        "lightning-bolt",
    ];
    const CLERIC_SPELL_IDS: [&'static str; 8] = [
        "sacred-flame",
        "cure-wounds",
        "healing-word",
        "inflict-wounds",
        "bless",
        "bane",
        "guiding-bolt",
        "shield-of-faith",
    ];

    pub fn new(library: &'library ContentLibrary) -> HeroRoster<'library> {
        HeroRoster { library }
    }

    pub fn create_hero(&self, hero_id: &str) -> StatBlock {
        match hero_id {
            "ser-aldric" => HeroRoster::create_ser_aldric(),
            "brannoc" => HeroRoster::create_brannoc(),
            "mirelle" => self.create_mirelle(),
            "tobren" => self.create_tobren(),
            _ => panic!("--heroes takes ser-aldric, brannoc, mirelle and tobren"),
        }
    }

    fn create_ser_aldric() -> StatBlock {
        StatBlock {
            name: String::from("Ser Aldric"),
            ability_scores: AbilityScores {
                strength: 16,
                dexterity: 12,
                constitution: 14,
                intelligence: 10,
                wisdom: 11,
                charisma: 13,
            },
            saving_throw_proficiencies: vec![Ability::Strength, Ability::Constitution],
            armor_class: 18,
            maximum_hit_points: 22,
            attacks: vec![HeroRoster::create_melee_attack(
                "Longsword",
                Ability::Strength,
                "1d8+3",
                DamageType::Slashing,
            )],
            ..HeroRoster::create_plain_hero()
        }
    }

    fn create_brannoc() -> StatBlock {
        StatBlock {
            name: String::from("Brannoc"),
            ability_scores: AbilityScores {
                strength: 14,
                dexterity: 10,
                constitution: 14,
                intelligence: 10,
                wisdom: 15,
                charisma: 12,
            },
            saving_throw_proficiencies: vec![Ability::Wisdom, Ability::Charisma],
            armor_class: 16,
            maximum_hit_points: 20,
            speed_in_feet: 25,
            attacks: vec![HeroRoster::create_melee_attack(
                "Warhammer",
                Ability::Strength,
                "1d8+2",
                DamageType::Bludgeoning,
            )],
            ..HeroRoster::create_plain_hero()
        }
    }

    fn create_mirelle(&self) -> StatBlock {
        StatBlock {
            name: String::from("Mirelle"),
            ability_scores: AbilityScores {
                strength: 8,
                dexterity: 14,
                constitution: 14,
                intelligence: 17,
                wisdom: 12,
                charisma: 10,
            },
            proficiency_bonus: HeroRoster::CASTER_PROFICIENCY_BONUS,
            saving_throw_proficiencies: vec![Ability::Intelligence, Ability::Wisdom],
            armor_class: 12,
            maximum_hit_points: 32,
            attacks: vec![HeroRoster::create_melee_attack(
                "Dagger",
                Ability::Dexterity,
                "1d4+2",
                DamageType::Piercing,
            )],
            spellcasting: Some(
                self.create_spellcasting(Ability::Intelligence, &HeroRoster::WIZARD_SPELL_IDS),
            ),
            ..HeroRoster::create_plain_hero()
        }
    }

    fn create_tobren(&self) -> StatBlock {
        StatBlock {
            name: String::from("Tobren"),
            ability_scores: AbilityScores {
                strength: 14,
                dexterity: 10,
                constitution: 14,
                intelligence: 10,
                wisdom: 16,
                charisma: 12,
            },
            proficiency_bonus: HeroRoster::CASTER_PROFICIENCY_BONUS,
            saving_throw_proficiencies: vec![Ability::Wisdom, Ability::Charisma],
            armor_class: 16,
            maximum_hit_points: 38,
            attacks: vec![HeroRoster::create_melee_attack(
                "Mace",
                Ability::Strength,
                "1d6+2",
                DamageType::Bludgeoning,
            )],
            spellcasting: Some(
                self.create_spellcasting(Ability::Wisdom, &HeroRoster::CLERIC_SPELL_IDS),
            ),
            ..HeroRoster::create_plain_hero()
        }
    }

    fn create_spellcasting(&self, ability: Ability, spell_ids: &[&str]) -> Spellcasting {
        let mut spells: Vec<Spell> = Vec::new();
        for spell_id in spell_ids {
            spells.push(
                self.library
                    .find_spell(spell_id)
                    .expect("both editions have the spells the heroes know")
                    .create_spell(),
            );
        }
        Spellcasting {
            ability,
            caster_level: HeroRoster::CASTER_LEVEL,
            spell_slots: SpellSlots::from_first_level(&HeroRoster::CASTER_SPELL_SLOTS),
            spells,
            innate_castings: Vec::new(),
        }
    }

    fn create_melee_attack(
        name: &str,
        ability: Ability,
        dice: &str,
        damage_type: DamageType,
    ) -> AttackDefinition {
        AttackDefinition {
            name: String::from(name),
            range: AttackRange::Melee { reach_in_feet: 5 },
            attack_bonus: AttackBonus::Calculated {
                ability,
                is_proficient: true,
                extra_bonus: 0,
            },
            recharge: None,
            cost: AttackCost::Action,
            is_finesse: false,
            miss_effects: Vec::new(),
            hit_effects: vec![Effect::Damage {
                dice: DiceExpression::parse(dice).expect("valid dice expression"),
                damage_type,
            }],
        }
    }

    fn create_plain_hero() -> StatBlock {
        StatBlock {
            name: String::from("Hero"),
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
            is_wearing_armor: true,
            maximum_hit_points: 10,
            initiative_bonus: None,
            speed_in_feet: 30,
            special_speeds: Vec::new(),
            damage_affinities: DamageAffinities::default(),
            condition_immunities: Vec::new(),
            is_immune_to_exhaustion: false,
            can_make_death_saving_throws: true,
            traits: Vec::new(),
            resources: Vec::new(),
            bonus_action_options: Vec::new(),
            attacks: Vec::new(),
            multiattack: Multiattack::default(),
            special_actions: Vec::new(),
            spellcasting: None,
        }
    }
}
