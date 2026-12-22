use rules::combatants::{DeathSavingThrowOutcome, LifeState};
use rules::dice::D20Roll;

fn dying(successes: u32, failures: u32) -> LifeState {
    LifeState::Dying {
        successes,
        failures,
    }
}

#[test]
fn death_saving_throw_outcomes_follow_the_d20() {
    let expected_outcome_per_roll: [(u32, DeathSavingThrowOutcome); 5] = [
        (1, DeathSavingThrowOutcome::TwoFailures),
        (9, DeathSavingThrowOutcome::Failure),
        (10, DeathSavingThrowOutcome::Success),
        (19, DeathSavingThrowOutcome::Success),
        (20, DeathSavingThrowOutcome::RegainOneHitPoint),
    ];

    for (die_result, expected_outcome) in expected_outcome_per_roll {
        let death_saving_throw_roll: D20Roll = D20Roll::Normal { die_result };
        assert_eq!(
            DeathSavingThrowOutcome::from_roll(death_saving_throw_roll, i64::from(die_result)),
            expected_outcome,
            "rolled {die_result}"
        );
    }
}

#[test]
fn successes_and_failures_accumulate() {
    assert_eq!(
        dying(0, 0).after_death_saving_throw(DeathSavingThrowOutcome::Success),
        dying(1, 0)
    );
    assert_eq!(
        dying(1, 0).after_death_saving_throw(DeathSavingThrowOutcome::Failure),
        dying(1, 1)
    );
    assert_eq!(
        dying(1, 0).after_death_saving_throw(DeathSavingThrowOutcome::TwoFailures),
        dying(1, 2)
    );
}

#[test]
fn three_successes_make_the_creature_stable() {
    assert_eq!(
        dying(2, 2).after_death_saving_throw(DeathSavingThrowOutcome::Success),
        LifeState::Stable
    );
}

#[test]
fn three_failures_kill_the_creature() {
    assert_eq!(
        dying(2, 2).after_death_saving_throw(DeathSavingThrowOutcome::Failure),
        LifeState::Dead
    );
    assert_eq!(
        dying(0, 1).after_death_saving_throw(DeathSavingThrowOutcome::TwoFailures),
        LifeState::Dead
    );
}

#[test]
fn a_natural_twenty_wakes_the_creature() {
    assert_eq!(
        dying(1, 2).after_death_saving_throw(DeathSavingThrowOutcome::RegainOneHitPoint),
        LifeState::Alive
    );
}

#[test]
fn death_saving_throws_change_nothing_unless_the_creature_is_dying() {
    for life_state in [LifeState::Alive, LifeState::Stable, LifeState::Dead] {
        assert_eq!(
            life_state.after_death_saving_throw(DeathSavingThrowOutcome::Failure),
            life_state
        );
    }
}

#[test]
fn damage_at_zero_hit_points_adds_one_failure_and_a_critical_hit_adds_two() {
    assert_eq!(
        dying(1, 0).after_damage_at_zero_hit_points(false),
        dying(1, 1)
    );
    assert_eq!(
        dying(1, 0).after_damage_at_zero_hit_points(true),
        dying(1, 2)
    );
    assert_eq!(
        dying(1, 2).after_damage_at_zero_hit_points(false),
        LifeState::Dead
    );
}

#[test]
fn damage_to_a_stable_creature_starts_the_dying_again() {
    assert_eq!(
        LifeState::Stable.after_damage_at_zero_hit_points(false),
        dying(0, 1)
    );
}
