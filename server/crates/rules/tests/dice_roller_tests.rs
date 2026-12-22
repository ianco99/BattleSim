use rules::dice::{AdvantageState, D20Roll, DiceExpression, DiceRoll, DiceRoller};

#[test]
fn rolling_an_expression_adds_every_die_and_the_modifier() {
    let mut dice_roller: DiceRoller = DiceRoller::preset(vec![3, 5]);
    let dice_roll: DiceRoll = dice_roller.roll(DiceExpression::parse("2d6+1").unwrap());
    assert_eq!(dice_roll.die_results(), &[3, 5]);
    assert_eq!(dice_roll.total(), 9);
}

#[test]
fn a_flat_expression_rolls_no_dice() {
    let mut dice_roller: DiceRoller = DiceRoller::preset(vec![]);
    let dice_roll: DiceRoll = dice_roller.roll(DiceExpression::parse("4").unwrap());
    assert!(dice_roll.die_results().is_empty());
    assert_eq!(dice_roll.total(), 4);
}

#[test]
fn a_negative_total_counts_as_zero() {
    let mut dice_roller: DiceRoller = DiceRoller::preset(vec![1]);
    let dice_roll: DiceRoll = dice_roller.roll(DiceExpression::parse("1d4-5").unwrap());
    assert_eq!(dice_roll.total(), -4);
    assert_eq!(dice_roll.total_at_least_zero(), 0);
}

#[test]
fn advantage_keeps_the_higher_die() {
    let mut dice_roller: DiceRoller = DiceRoller::preset(vec![7, 15]);
    let d20_roll: D20Roll = dice_roller.roll_d20(AdvantageState::Advantage);
    assert_eq!(d20_roll.kept_die_result(), 15);
    assert_eq!(d20_roll.advantage_state(), AdvantageState::Advantage);
}

#[test]
fn disadvantage_keeps_the_lower_die() {
    let mut dice_roller: DiceRoller = DiceRoller::preset(vec![7, 15]);
    let d20_roll: D20Roll = dice_roller.roll_d20(AdvantageState::Disadvantage);
    assert_eq!(d20_roll.kept_die_result(), 7);
}

#[test]
fn a_normal_d20_rolls_one_die() {
    let mut dice_roller: DiceRoller = DiceRoller::preset(vec![20]);
    let d20_roll: D20Roll = dice_roller.roll_d20(AdvantageState::Normal);
    assert!(d20_roll.is_natural_twenty());
    assert!(!d20_roll.is_natural_one());
}

#[test]
fn the_same_seed_produces_the_same_rolls() {
    let expression: DiceExpression = DiceExpression::parse("100d20").unwrap();
    let first_roll: DiceRoll = DiceRoller::seeded(42).roll(expression);
    let second_roll: DiceRoll = DiceRoller::seeded(42).roll(expression);
    assert_eq!(first_roll, second_roll);
}

#[test]
fn different_seeds_produce_different_rolls() {
    let expression: DiceExpression = DiceExpression::parse("100d20").unwrap();
    let first_roll: DiceRoll = DiceRoller::seeded(1).roll(expression);
    let second_roll: DiceRoll = DiceRoller::seeded(2).roll(expression);
    assert_ne!(first_roll, second_roll);
}

#[test]
fn seeded_rolls_stay_in_range_and_reach_every_face() {
    let mut rolls_per_face: [u32; 6] = [0; 6];
    let dice_roll: DiceRoll = DiceRoller::seeded(7).roll(DiceExpression::parse("1000d6").unwrap());

    for die_result in dice_roll.die_results() {
        assert!((1..=6).contains(die_result), "rolled {die_result} on a d6");
        let face_index: usize = usize::try_from(*die_result - 1).unwrap();
        rolls_per_face[face_index] += 1;
    }

    for (face_index, roll_count) in rolls_per_face.iter().enumerate() {
        assert!(*roll_count > 0, "face {} never came up", face_index + 1);
    }
}
