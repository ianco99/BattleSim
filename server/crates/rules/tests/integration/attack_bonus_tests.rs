use rules::attacks::AttackBonus;
use rules::combatants::{Ability, AbilityScores};

fn ability_scores_with_strength(strength: u32) -> AbilityScores {
    AbilityScores {
        strength,
        dexterity: 10,
        constitution: 10,
        intelligence: 10,
        wisdom: 10,
        charisma: 10,
    }
}

#[test]
fn a_set_value_ignores_abilities_and_proficiency() {
    let attack_bonus: AttackBonus = AttackBonus::Set { value: 7 };
    assert_eq!(attack_bonus.value(&ability_scores_with_strength(20), 6), 7);
}

#[test]
fn a_calculated_bonus_adds_the_ability_modifier_and_proficiency() {
    let attack_bonus: AttackBonus = AttackBonus::Calculated {
        ability: Ability::Strength,
        is_proficient: true,
        extra_bonus: 0,
    };
    assert_eq!(
        attack_bonus.value(&ability_scores_with_strength(16), 3),
        3 + 3
    );
}

#[test]
fn a_calculated_bonus_without_proficiency_uses_only_the_modifier() {
    let attack_bonus: AttackBonus = AttackBonus::Calculated {
        ability: Ability::Strength,
        is_proficient: false,
        extra_bonus: 0,
    };
    assert_eq!(attack_bonus.value(&ability_scores_with_strength(16), 3), 3);
}

#[test]
fn a_calculated_bonus_includes_the_extra_bonus() {
    let attack_bonus: AttackBonus = AttackBonus::Calculated {
        ability: Ability::Strength,
        is_proficient: true,
        extra_bonus: 1,
    };
    assert_eq!(
        attack_bonus.value(&ability_scores_with_strength(16), 2),
        3 + 2 + 1
    );
}

#[test]
fn a_low_ability_score_can_make_the_bonus_negative() {
    let attack_bonus: AttackBonus = AttackBonus::Calculated {
        ability: Ability::Strength,
        is_proficient: false,
        extra_bonus: 0,
    };
    assert_eq!(attack_bonus.value(&ability_scores_with_strength(8), 2), -1);
}

#[test]
fn describes_how_the_bonus_is_made() {
    let calculated_attack_bonus: AttackBonus = AttackBonus::Calculated {
        ability: Ability::Dexterity,
        is_proficient: true,
        extra_bonus: 1,
    };
    assert_eq!(
        calculated_attack_bonus.to_string(),
        "Dexterity modifier + proficiency bonus +1"
    );
    assert_eq!(AttackBonus::Set { value: -2 }.to_string(), "set to -2");
}
