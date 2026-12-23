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
fn modifiers_follow_the_ability_score_table() {
    let expected_modifier_per_score: [(u32, i64); 11] = [
        (1, -5),
        (2, -4),
        (3, -4),
        (8, -1),
        (9, -1),
        (10, 0),
        (11, 0),
        (12, 1),
        (15, 2),
        (20, 5),
        (30, 10),
    ];

    for (score, expected_modifier) in expected_modifier_per_score {
        let ability_scores: AbilityScores = ability_scores_with_strength(score);
        assert_eq!(
            ability_scores.modifier(Ability::Strength),
            expected_modifier,
            "score {score}"
        );
    }
}

#[test]
fn each_ability_reads_its_own_score() {
    let ability_scores: AbilityScores = AbilityScores {
        strength: 11,
        dexterity: 12,
        constitution: 13,
        intelligence: 14,
        wisdom: 15,
        charisma: 16,
    };

    assert_eq!(ability_scores.score(Ability::Strength), 11);
    assert_eq!(ability_scores.score(Ability::Dexterity), 12);
    assert_eq!(ability_scores.score(Ability::Constitution), 13);
    assert_eq!(ability_scores.score(Ability::Intelligence), 14);
    assert_eq!(ability_scores.score(Ability::Wisdom), 15);
    assert_eq!(ability_scores.score(Ability::Charisma), 16);
}
