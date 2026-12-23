use rules::dice::{DiceExpression, DiceExpressionError};

#[test]
fn parses_dice_count_die_sides_and_modifier() {
    let expression: DiceExpression = DiceExpression::parse("2d6+3").unwrap();
    assert_eq!(expression.dice_count(), 2);
    assert_eq!(expression.die_sides(), 6);
    assert_eq!(expression.flat_modifier(), 3);
}

#[test]
fn a_missing_dice_count_means_one_die() {
    let expression: DiceExpression = DiceExpression::parse("d20").unwrap();
    assert_eq!(expression.dice_count(), 1);
    assert_eq!(expression.die_sides(), 20);
    assert_eq!(expression.flat_modifier(), 0);
}

#[test]
fn parses_a_negative_modifier() {
    let expression: DiceExpression = DiceExpression::parse("1d4-1").unwrap();
    assert_eq!(expression.flat_modifier(), -1);
}

#[test]
fn ignores_whitespace_and_letter_case() {
    let expression: DiceExpression = DiceExpression::parse(" 2D6 + 3 ").unwrap();
    assert_eq!(expression, DiceExpression::parse("2d6+3").unwrap());
}

#[test]
fn a_plain_number_is_a_flat_value_with_no_dice() {
    let expression: DiceExpression = DiceExpression::parse("4").unwrap();
    assert_eq!(expression.dice_count(), 0);
    assert_eq!(expression.flat_modifier(), 4);
}

#[test]
fn rejects_malformed_expressions() {
    assert_eq!(DiceExpression::parse("  "), Err(DiceExpressionError::Empty));
    assert_eq!(
        DiceExpression::parse("abc"),
        Err(DiceExpressionError::Unrecognized {
            expression: String::from("abc")
        })
    );
    assert_eq!(
        DiceExpression::parse("0d6"),
        Err(DiceExpressionError::InvalidDiceCount {
            expression: String::from("0d6")
        })
    );
    assert_eq!(
        DiceExpression::parse("2d"),
        Err(DiceExpressionError::InvalidDieSides {
            expression: String::from("2d")
        })
    );
    assert_eq!(
        DiceExpression::parse("2d0"),
        Err(DiceExpressionError::InvalidDieSides {
            expression: String::from("2d0")
        })
    );
    assert_eq!(
        DiceExpression::parse("2d6+"),
        Err(DiceExpressionError::InvalidModifier {
            expression: String::from("2d6+")
        })
    );
    assert_eq!(
        DiceExpression::parse("2d6+3+1"),
        Err(DiceExpressionError::InvalidModifier {
            expression: String::from("2d6+3+1")
        })
    );
}

#[test]
fn displays_in_standard_notation() {
    let texts: [&str; 4] = ["2d6+3", "1d8", "1d4-1", "4"];
    for text in texts {
        assert_eq!(DiceExpression::parse(text).unwrap().to_string(), text);
    }
    assert_eq!(DiceExpression::parse("d20").unwrap().to_string(), "1d20");
}

#[test]
fn doubling_the_dice_keeps_the_modifier_once() {
    let expression: DiceExpression = DiceExpression::parse("2d6+3").unwrap();
    assert_eq!(expression.with_doubled_dice().to_string(), "4d6+3");
}
