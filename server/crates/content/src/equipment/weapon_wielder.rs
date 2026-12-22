use rules::attacks::{AttackBonus, AttackCost, AttackDefinition, AttackFilter};
use rules::combatants::Ability;
use rules::effects::Effect;

use crate::characters::CharacterNumbers;
use crate::equipment::WeaponDefinition;

#[derive(Clone, Debug)]
pub struct WeaponWielder {
    pub numbers: CharacterNumbers,
    pub has_shield: bool,
    pub can_attack_offhand: bool,
    pub can_use_dexterity_for_simple_weapons: bool,
    pub is_modifier_on_offhand_damage: bool,
    pub damage_with_one_melee_weapon: i64,
    pub attack_roll_bonuses: Vec<(i64, AttackFilter)>,
    pub hit_effects: Vec<(Vec<Effect>, AttackFilter)>,
}

impl WeaponWielder {
    pub fn ability_for(&self, weapon: &WeaponDefinition) -> Ability {
        if weapon.is_ranged() {
            return Ability::Dexterity;
        }
        let can_use_dexterity: bool = weapon.is_finesse
            || (self.can_use_dexterity_for_simple_weapons && weapon.is_monk_weapon());
        if can_use_dexterity
            && self.numbers.modifier(Ability::Dexterity) > self.numbers.modifier(Ability::Strength)
        {
            return Ability::Dexterity;
        }
        Ability::Strength
    }

    pub fn strengthen(&self, attack: &mut AttackDefinition) {
        for (amount, filter) in &self.attack_roll_bonuses {
            if filter.includes(attack)
                && let AttackBonus::Calculated { extra_bonus, .. } = &mut attack.attack_bonus
            {
                *extra_bonus += amount;
            }
        }
        for (effects, filter) in &self.hit_effects {
            if filter.includes(attack) {
                attack.hit_effects.extend_from_slice(effects);
            }
        }
    }

    pub fn offhand_damage_modifier(&self, ability: Ability) -> i64 {
        let modifier: i64 = self.numbers.modifier(ability);
        if self.is_modifier_on_offhand_damage {
            return modifier;
        }
        modifier.min(0)
    }

    pub fn offhand_attack_cost(&self) -> AttackCost {
        AttackCost::BonusActionAfterAttack
    }
}
